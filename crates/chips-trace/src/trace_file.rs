//! The form of a trace: the text that `chips trace` prints and `chips check-trace` reads. It has these
//! lines, and nothing else, so that a person can write it with a tool that knows nothing about chips.

use crate::Bad;
use crate::paths::clear_form;
use chips_core::{is_fingerprint, is_id};
use std::collections::BTreeSet;

/// A trace as its form says it: its requirement, the fingerprint of its tests, and each file.
pub struct ReadTrace {
    /// The id of the requirement.
    pub requirement: String,
    /// The SHA-256 of the list of the tests of the requirement.
    pub tests_sha256: String,
    /// Each file with a line that ran, in the order of the bytes of the paths.
    pub files: Vec<TraceFile>,
}

/// One file of a trace.
pub struct TraceFile {
    /// The path in the folder, with `/` between its parts.
    pub path: String,
    /// The SHA-256 of the file when the trace was made.
    pub sha256: String,
    /// The runs of lines that ran, each as its first and its last number, in the order of the file.
    /// A single line `n` is `(n, n)`.
    pub lines: Vec<(u64, u64)>,
}

/// The lines of a text, with their numbers. A last line that has no line end is wrong at its own
/// number, so it is refused when it is taken, and no line after it is looked at.
struct Cursor<'a> {
    lines: Vec<&'a str>,
    taken: usize,
    /// Whether the text ends with a line end, or is empty.
    complete: bool,
}

impl<'a> Cursor<'a> {
    fn new(text: &'a str) -> Cursor<'a> {
        let mut lines: Vec<&str> = text.split('\n').collect();
        if text.ends_with('\n') {
            lines.pop();
        }
        Cursor {
            lines,
            taken: 0,
            complete: text.is_empty() || text.ends_with('\n'),
        }
    }

    /// The next line and its number. A line that is missing has the number it must have.
    fn take_line(&mut self) -> Result<(usize, &'a str), Bad> {
        let line = *self
            .lines
            .get(self.taken)
            .ok_or_else(|| Bad::at(self.taken + 1, "a line is missing"))?;
        self.taken += 1;
        if !self.complete && self.taken == self.lines.len() {
            return Err(Bad::at(self.taken, "the last line has no line end"));
        }
        Ok((self.taken, line))
    }

    /// Whether every line has been taken.
    fn done(&self) -> bool {
        self.taken == self.lines.len()
    }
}

/// Reads a trace in its one form.
///
/// # Errors
///
/// The first line that is not of the form, with its number. A last line with no line end is wrong
/// at its own number.
pub fn read_trace(text: &str) -> Result<ReadTrace, Bad> {
    let mut cursor = Cursor::new(text);
    let (n, line) = cursor.take_line()?;
    if line != "trace: 1" {
        return Err(Bad::at(n, "the first line is not trace: 1"));
    }
    let (n, line) = cursor.take_line()?;
    let requirement = match line.strip_prefix("requirement: ") {
        Some(id) if is_id(id.as_bytes()) => id.to_string(),
        _ => return Err(Bad::at(n, "the line is not requirement: and an id")),
    };
    let (n, line) = cursor.take_line()?;
    let tests_sha256 = sha_field(n, line, "tests-sha256: ")?;
    let mut files: Vec<TraceFile> = Vec::new();
    // A trace has one file or more, so the first file is read even when the text ends before it.
    while files.is_empty() || !cursor.done() {
        let (n, line) = cursor.take_line()?;
        let path = match line.strip_prefix("file: ") {
            Some(path) if clear_form(path) => path,
            _ => return Err(Bad::at(n, "the line is not file: and a path in the folder")),
        };
        if files.last().is_some_and(|last| last.path.as_str() >= path) {
            return Err(Bad::at(
                n,
                "the files are not in the order of the bytes of their paths, or one is there two times",
            ));
        }
        let (n, line) = cursor.take_line()?;
        let sha256 = sha_field(n, line, "file-sha256: ")?;
        let (n, line) = cursor.take_line()?;
        let lines = lines_of(n, line)?;
        files.push(TraceFile {
            path: path.to_string(),
            sha256,
            lines,
        });
    }
    Ok(ReadTrace {
        requirement,
        tests_sha256,
        files,
    })
}

/// Reads one line of a fingerprint: the prefix and 64 lowercase hex digits.
fn sha_field(n: usize, line: &str, prefix: &str) -> Result<String, Bad> {
    match line.strip_prefix(prefix) {
        Some(sha) if is_fingerprint(sha.as_bytes()) => Ok(sha.to_string()),
        _ => Err(Bad::at(
            n,
            format!("the line is not {prefix}and 64 lowercase hex digits"),
        )),
    }
}

/// Reads the `lines:` line. Its numbers go from small to large, with one space between them. A
/// part `a-b` has `a` below `b`, and two parts must not follow each other, because they would be
/// one part.
fn lines_of(n: usize, line: &str) -> Result<Vec<(u64, u64)>, Bad> {
    let wrong = || {
        Bad::at(
            n,
            "the lines are not numbers in order, with one part for each run and one space between them",
        )
    };
    let parts = line.strip_prefix("lines: ").ok_or_else(wrong)?;
    let mut last: Option<u64> = None;
    let mut runs = Vec::new();
    for token in parts.split(' ') {
        let (first, end) = match token.split_once('-') {
            Some((a, b)) => match (number(a), number(b)) {
                (Some(a), Some(b)) if a < b => (a, b),
                _ => return Err(wrong()),
            },
            None => match number(token) {
                Some(a) => (a, a),
                None => return Err(wrong()),
            },
        };
        if last.is_some_and(|prev| first <= prev + 1) {
            return Err(wrong());
        }
        last = Some(end);
        runs.push((first, end));
    }
    Ok(runs)
}

/// A number of a trace, and of the line of `chips graph`: digits with no 0 before them, at most 18
/// digits, and not 0. Eighteen digits are the most that fit in 64 bits with room to spare.
pub fn number(text: &str) -> Option<u64> {
    let bytes = text.as_bytes();
    let ok = !bytes.is_empty()
        && bytes.len() <= 18
        && bytes[0] != b'0'
        && bytes.iter().all(u8::is_ascii_digit);
    if ok { text.parse().ok() } else { None }
}

/// The text of the `lines:` line for the numbers of a file: runs of numbers with `-`, one space
/// between the parts. `4-6 9` is the lines 4, 5, 6 and 9.
pub fn ranges(lines: &BTreeSet<u64>) -> String {
    let mut parts: Vec<(u64, u64)> = Vec::new();
    for &number in lines {
        match parts.last_mut() {
            Some((_, end)) if end.saturating_add(1) == number => *end = number,
            _ => parts.push((number, number)),
        }
    }
    runs_text(&parts)
}

/// The runs of lines as the trace writes them on its `lines:` line: each run is `n` or `first-last`,
/// and the runs are joined by one space, in the order given. The audit writes its request the same
/// way, from the runs of a trace as they were read.
pub fn runs_text(runs: &[(u64, u64)]) -> String {
    runs.iter()
        .map(|&(first, last)| {
            if first == last {
                first.to_string()
            } else {
                format!("{first}-{last}")
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::number;

    #[test]
    fn a_number_is_digits_from_1_with_no_0_first_and_at_most_18_digits() {
        assert_eq!(number("5"), Some(5));
        assert_eq!(number("999999999999999999"), Some(999_999_999_999_999_999));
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
            assert_eq!(number(bad), None, "{bad}");
        }
    }
}
