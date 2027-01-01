//! The graph of day 23: `chips graph <folder> <traces> <file> <line>` says which requirements are
//! behind one line of a file. It joins the documents of the requirements, their tests and the
//! current traces of day 21, and it answers in JSON. It names each requirement with no current
//! trace too, because an empty list alone would look as if nothing can break.
//!
//! The answer is made each time. chips writes no file, starts no program, uses no network and does
//! not ask the clock.

mod answer;
mod traces;

use answer::Entry;
use chips_approvals::read_tests;
use chips_plugin::{Exit, Plugin, report};
use chips_tests::Finder;
use chips_trace::{Look, Today, compare, file_of};
use std::collections::{BTreeSet, HashSet};
use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips graph <folder> <traces> <file> <line>";

/// The largest line number that chips reads: 18 digits, so that it fits in a number of 64 bits.
const LINE_DIGITS: usize = 18;

/// The plugin of `chips graph`. It holds the finders of the build, which are the second parts of
/// the commands that find tests.
pub struct Graph<'a> {
    /// The second parts of the commands that find tests, in the order of the build.
    pub finders: &'a [Finder],
}

impl Plugin for Graph<'_> {
    fn name(&self) -> &'static str {
        "graph"
    }

    fn summary(&self) -> &'static str {
        "Print the requirements behind one line of a file, with their tests and their traces, as JSON"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, traces, file, line] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        // The line is checked before any file is read, so a wrong line is the answer of the command.
        let Some(line) = number(line) else {
            writeln!(
                err,
                "line: the word is not a number from 1, with no 0 before it and at most {LINE_DIGITS} digits"
            )?;
            return Ok(Exit::Usage);
        };
        graph(
            Path::new(folder),
            Path::new(traces),
            file,
            line,
            self.finders,
            out,
            err,
        )
    }
}

/// A line number of the command line: digits with no 0 before them, from 1 to 18 digits.
fn number(word: &OsStr) -> Option<u64> {
    let bytes = word.as_encoded_bytes();
    let ok = (1..=LINE_DIGITS).contains(&bytes.len())
        && bytes[0] != b'0'
        && bytes.iter().all(u8::is_ascii_digit);
    if ok {
        std::str::from_utf8(bytes).ok()?.parse().ok()
    } else {
        None
    }
}

/// Answers the question. Each step stops the command with its lines when it has something to say,
/// in the order of the steps of the puzzle: the list of requirements, the tests, the folder of the
/// traces, the file and the line, and then the files of the traces.
fn graph(
    folder: &Path,
    traces: &Path,
    file: &OsStr,
    line: u64,
    finders: &[Finder],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    let rows = match chips_find::find(folder) {
        Ok(rows) => rows,
        Err(lines) => return report(err, &lines),
    };
    let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let tests = match read_tests(folder, &ids, finders) {
        Ok(tests) => tests,
        Err(lines) => return report(err, &lines),
    };
    let found = match traces::read(traces) {
        Ok(found) => found,
        Err(lines) => return report(err, &lines),
    };
    let Some(shown) = file.to_str() else {
        let line = format!("{}: the name is not UTF-8", file.to_string_lossy());
        return report(err, &[line]);
    };
    let mut forms = None;
    let rel = match file_of(folder, shown, &mut forms) {
        Ok(rel) => rel,
        Err(reason) => return report(err, &[format!("{shown}: {reason}")]),
    };
    // Each file is looked at one time, however many traces and questions name it.
    let mut today = Today::new(folder);
    match today.look(&rel) {
        Look::Gone(words) => return report(err, &[format!("{shown}: {words}")]),
        Look::Unclear(words) => return report(err, &[format!("{shown}: {words}")]),
        Look::Read { lines, .. } if line > *lines => {
            let text = format!("{shown}:{line}: the file has no such line");
            return report(err, &[text]);
        }
        Look::Read { .. } => {}
    }
    // The files of the traces of the list are read before any answer, and each unreadable one is
    // a line. A trace for an id that is not in the list does not count.
    let listed: Vec<_> = rows
        .iter()
        .filter_map(|row| found.get(&row.id).map(|trace| (row, trace)))
        .collect();
    let paths: BTreeSet<&str> = listed
        .iter()
        .flat_map(|(_, trace)| trace.files.iter().map(|file| file.path.as_str()))
        .collect();
    let mut unclear = Vec::new();
    for path in paths {
        if let Look::Unclear(words) = today.look(path) {
            unclear.push(format!("{path}: {words}"));
        }
    }
    if !unclear.is_empty() {
        return report(err, &unclear);
    }
    let mut unknown = Vec::new();
    let mut entries = Vec::new();
    for row in &rows {
        // A trace that is not current says nothing, so only a current trace is used below.
        let current = match found.get(&row.id) {
            None => {
                unknown.push((row.id.as_str(), "missing"));
                None
            }
            Some(trace) => {
                let diff = compare(trace, true, &tests, &mut today)?;
                if diff.lines.is_empty() && diff.unclear.is_empty() {
                    Some(trace)
                } else {
                    unknown.push((row.id.as_str(), "old"));
                    None
                }
            }
        };
        let places = tests.places(&row.id);
        let mut because = Vec::new();
        if row.path == rel {
            because.push("document");
        }
        if places.iter().any(|(path, _)| *path == rel) {
            because.push("test");
        }
        let has_line = current.is_some_and(|trace| {
            trace.files.iter().any(|f| {
                f.path == rel
                    && f.lines
                        .iter()
                        .any(|(first, last)| *first <= line && line <= *last)
            })
        });
        if has_line {
            because.push("code");
        }
        if !because.is_empty() {
            entries.push(Entry {
                id: &row.id,
                because,
                document: &row.path,
                tests: places,
                code: current.map(|trace| trace.files.as_slice()),
            });
        }
    }
    answer::write(out, &rel, line, &unknown, &entries)?;
    Ok(Exit::Pass)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_digits_from_1_with_no_0_first_and_at_most_18_digits() {
        assert_eq!(number(OsStr::new("5")), Some(5));
        assert_eq!(
            number(OsStr::new("999999999999999999")),
            Some(999_999_999_999_999_999)
        );
        for bad in [
            "",
            "0",
            "05",
            "-5",
            "+5",
            "5a",
            " 5",
            "5 ",
            "1000000000000000000",
            "٥",
        ] {
            assert_eq!(number(OsStr::new(bad)), None, "{bad}");
        }
    }
}
