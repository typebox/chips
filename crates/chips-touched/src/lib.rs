//! The command `chips touched <folder> <traces> <diff>`: which requirements a change touches, from the
//! traces of day 21 and the lines of the change. It runs no test and writes no file. A requirement
//! with no current trace gets the word `missing` or `old`, and never a word that says it is
//! untouched, because nobody knows which lines its tests ran.

mod check;
mod form;
mod touch;

use chips_approvals::read_tests;
use chips_core::file_bytes;
use chips_find::Row;
use chips_plugin::{Exit, Plugin, report};
use chips_tests::Finder;
use chips_trace::{ReadTrace, Today, compare, read_folder, unclear_lines};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips touched <folder> <traces> <diff>";

/// The largest diff that chips reads, in bytes: 64 MiB.
const LARGEST: usize = 64 << 20;

/// The plugin of `chips touched`. It holds the finders of the build, which are the second parts of
/// the commands that find tests.
pub struct Touched<'a> {
    /// The second parts of the commands that find tests, in the order of the build.
    pub finders: &'a [Finder],
}

impl Plugin for Touched<'_> {
    fn name(&self) -> &'static str {
        "touched"
    }

    fn summary(&self) -> &'static str {
        "Say which requirements a diff touches, from the traces of the tests, without running a test"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, traces, diff] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        touched(
            Path::new(folder),
            Path::new(traces),
            Path::new(diff),
            self.finders,
            out,
            err,
        )
    }
}

/// Reads the diff as bytes, with the refusals of the file: it must be a regular file of at most 64
/// MiB. `shown` is the path as the command line has it, and it starts the line.
fn read_diff(path: &Path, shown: &str) -> Result<Vec<u8>, String> {
    let bytes = file_bytes(path, LARGEST).map_err(|e| format!("{shown}: {e}"))?;
    if bytes.len() > LARGEST {
        return Err(format!("{shown}: larger than 64 MiB"));
    }
    Ok(bytes)
}

/// Answers the question. Each step stops the command with its lines when it has something to say,
/// in this order: the requirements, the tests, the folder of the traces, the form of the diff, the
/// diff against the folder, and then the files of the traces.
fn touched(
    folder: &Path,
    traces: &Path,
    diff_path: &Path,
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
    let found = match read_folder(traces) {
        Ok(found) => found,
        Err(lines) => return report(err, &lines),
    };
    let shown = diff_path.display().to_string();
    let bytes = match read_diff(diff_path, &shown) {
        Ok(bytes) => bytes,
        Err(line) => return report(err, &[line]),
    };
    let files = match form::read(&bytes) {
        Ok(files) => files,
        Err(wrong) => return report(err, &[format!("{shown}:{}: {}", wrong.line, wrong.reason)]),
    };
    let changes = files
        .iter()
        .flat_map(|file| &file.hunks)
        .flat_map(|hunk| &hunk.body)
        .any(|body| body.sign != form::Sign::Same);
    if !changes {
        return report(err, &[format!("{shown}: no line of the diff changes")]);
    }
    let before = match check::check(folder, &files) {
        Ok(before) => before,
        Err(wrong) => return report(err, &[format!("{shown}:{}: {}", wrong.line, wrong.reason)]),
    };
    // Each file of a trace is looked at one time, however many traces name it.
    let mut today = Today::new(folder);
    let unclear = unclear_lines(&mut today, rows.iter().filter_map(|row| found.get(&row.id)));
    if !unclear.is_empty() {
        return report(err, &unclear);
    }
    let answer = Answer {
        rows: &rows,
        found: &found,
        files: &files,
        before: &before,
    };
    answer.write(&tests, &mut today, out)
}

/// What the answer needs of the command: the requirements, the traces, the files of the diff and
/// the bytes of each file before the change.
struct Answer<'a, 'b> {
    /// The requirements, in the order of `chips find`.
    rows: &'a [Row],
    /// The traces of the folder, by the id of their requirement.
    found: &'a HashMap<String, ReadTrace>,
    /// The files of the diff, in its order.
    files: &'a [form::File<'b>],
    /// The bytes of each file before the change, in the order of `files`.
    before: &'a [Vec<u8>],
}

impl Answer<'_, '_> {
    /// Writes one line for each requirement: its id, two spaces, and the words that say how the
    /// diff touches it. A requirement with no word at all is `untouched`.
    fn write(
        &self,
        tests: &chips_approvals::Tests,
        today: &mut Today,
        out: &mut dyn Write,
    ) -> io::Result<Exit> {
        let diff_paths: HashSet<&str> = self.files.iter().map(|file| file.path.as_str()).collect();
        let mut touched: BTreeMap<&str, BTreeSet<u64>> = BTreeMap::new();
        for (file, bytes) in self.files.iter().zip(self.before) {
            let len = form::lines_of(bytes).len() as u64;
            touched.insert(file.path.as_str(), touch::touched(file, len));
        }
        for row in self.rows {
            let mut words = Vec::new();
            if diff_paths.contains(row.path.as_str()) {
                words.push("document");
            }
            if tests
                .places(&row.id)
                .iter()
                .any(|(path, _)| diff_paths.contains(path))
            {
                words.push("test");
            }
            match self.found.get(&row.id) {
                None => words.push("missing"),
                Some(trace) => {
                    let diff = compare(trace, true, tests, today)?;
                    if !diff.lines.is_empty() {
                        words.push("old");
                    } else if let Some(word) = trace_word(trace, &touched) {
                        words.push(word);
                    }
                }
            }
            if words.is_empty() {
                words.push("untouched");
            }
            writeln!(out, "{}  {}", row.id, words.join(" "))?;
        }
        Ok(Exit::Pass)
    }
}

/// The word of a current trace: `code` when the change touches a line that the tests ran, `file`
/// when the change has a file of the trace and touches none of its lines, and nothing otherwise.
fn trace_word(trace: &ReadTrace, touched: &BTreeMap<&str, BTreeSet<u64>>) -> Option<&'static str> {
    let mut file = false;
    for trace_file in &trace.files {
        let Some(lines) = touched.get(trace_file.path.as_str()) else {
            continue;
        };
        file = true;
        if lines.iter().any(|line| ran(&trace_file.lines, *line)) {
            return Some("code");
        }
    }
    file.then_some("file")
}

/// Whether a line is in one of the runs of a trace. The runs are in order and do not overlap, so
/// the first run that ends at or after the line is the only one that can hold it.
fn ran(runs: &[(u64, u64)], line: u64) -> bool {
    let next = runs.partition_point(|(_, last)| *last < line);
    runs.get(next).is_some_and(|(first, _)| *first <= line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_in_a_run_only_between_its_first_and_last_number() {
        let runs = [(4, 6), (9, 9), (12, 20)];
        let ran_at: Vec<u64> = (1..=21).filter(|line| ran(&runs, *line)).collect();
        assert_eq!(ran_at, [4, 5, 6, 9, 12, 13, 14, 15, 16, 17, 18, 19, 20]);
        assert!(!ran(&[], 1));
    }
}
