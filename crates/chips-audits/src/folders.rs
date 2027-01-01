//! What both commands read from the folder: the requirements, their tests and their traces. Each
//! file is read once for the list of the tests, and the bytes of each file of a request are read
//! again here, so that they are compared with the fingerprints of the trace before they are used.

use crate::request::request_bytes;
use chips_approvals::{Tests, read_tests};
use chips_core::{file_bytes, sha256_hex};
use chips_find::{Row, documents};
use chips_tests::Finder;
use chips_trace::{Disk, ReadTrace, Today, compare, read_folder, unclear_lines};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The largest file of a request: 1 MiB. One byte more is read, so that a larger file is seen.
const LIMIT: usize = 1 << 20;

/// Where a requirement is on the disk, and the fingerprint that the list gave it.
struct Requirement {
    /// The path in the list, such as `docs/requirements/RQ-one-door.md`.
    path: String,
    /// The path on the disk, which is read for the bytes of the request.
    disk: PathBuf,
    /// The fingerprint of the bytes that `chips find` read.
    sha256: String,
}

/// The state of the folders for one command: the requirements, the tests, the traces and the files
/// of today.
pub struct Folders {
    /// The folder of the traces, as the command line has it. It starts each line about a trace.
    traces_shown: String,
    /// Each requirement of the list, by its id.
    requirements: HashMap<String, Requirement>,
    /// The tests of the list, with the bytes of each file that has one.
    tests: Tests,
    /// Each trace of the folder of traces, by the id of its requirement.
    traces: HashMap<String, ReadTrace>,
    /// What each file of the folder is today. `chips trace` and `chips graph` ask the same questions.
    today: Today,
    /// The names on the disk for each path, which never follows a link.
    disk: Disk,
}

impl Folders {
    /// Reads the tests and the traces of the folder, for the requirements `rows` of the list. The
    /// lines of each wrong folder are the answer.
    ///
    /// # Errors
    ///
    /// The lines for standard error, from the first folder that is wrong.
    pub fn new(
        folder: &Path,
        traces: &Path,
        finders: &[Finder],
        rows: &[Row],
    ) -> Result<Folders, Vec<String>> {
        let docs = documents(folder)?;
        let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
        let tests = read_tests(folder, &ids, finders)?;
        let traces_map = read_folder(traces)?;
        let mut requirements = HashMap::new();
        for row in rows {
            let Some(doc) = docs.iter().find(|doc| doc.path == row.path) else {
                return Err(vec![format!(
                    "{}: the document is not in the list",
                    row.path
                )]);
            };
            let requirement = Requirement {
                path: row.path.clone(),
                disk: doc.disk.clone(),
                sha256: row.sha256.clone(),
            };
            requirements.insert(row.id.clone(), requirement);
        }
        Ok(Folders {
            traces_shown: traces.to_string_lossy().into_owned(),
            requirements,
            tests,
            traces: traces_map,
            today: Today::new(folder),
            disk: Disk::new(folder),
        })
    }

    /// The lines for the files of the traces of these requirements that chips cannot read: one line
    /// for each, in the order of the bytes of the paths. A trace that is missing is no line here.
    pub fn unreadable<'a>(&mut self, ids: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        let traces: Vec<&ReadTrace> = ids
            .into_iter()
            .filter_map(|id| self.traces.get(id))
            .collect();
        unclear_lines(&mut self.today, traces)
    }

    /// The bytes of the request of `id` for `model`, as they are today. The trace of `id` must be
    /// there and be current, and each file of the request must be UTF-8 and at most 1 MiB. Each
    /// wrong thing is one line, which is the answer when there are no bytes.
    ///
    /// # Errors
    ///
    /// The lines for standard error, in the order of the steps of the puzzle, or in the order of the
    /// bytes of the paths for the files that are too large or not UTF-8.
    pub fn request(&mut self, id: &str, model: &str) -> Result<Vec<u8>, Vec<String>> {
        let shown = format!("{}/{id}.txt", self.traces_shown);
        let Some(trace) = self.traces.get(id) else {
            return Err(vec![format!(
                "{shown}: there is no trace of this requirement"
            )]);
        };
        let Some(requirement) = self.requirements.get(id) else {
            return Err(vec![format!(
                "{id}: there is no requirement with this id in the list"
            )]);
        };
        let diff = compare(trace, true, &self.tests, &mut self.today)
            .map_err(|e| vec![format!("{shown}: {e}")])?;
        if !diff.unclear.is_empty() {
            return Err(diff.unclear);
        }
        if !diff.lines.is_empty() {
            return Err(diff
                .lines
                .iter()
                .map(|line| format!("{shown}: {line}"))
                .collect());
        }

        // Each part is a text of the request, with its path for the order of the lines of an error.
        let mut texts = Vec::new();
        let mut wrong: Vec<(String, String)> = Vec::new();
        let mut take = |path: &str, head: String, bytes: &[u8]| match part_text(&head, bytes) {
            Ok(text) => texts.push(text),
            Err(reason) => wrong.push((path.to_string(), format!("{path}: {reason}"))),
        };

        let bytes = file_bytes(&requirement.disk, LIMIT)
            .map_err(|e| vec![format!("{}: {e}", requirement.path)])?;
        if bytes.len() <= LIMIT && !sha_is(&bytes, &requirement.sha256) {
            return Err(vec![format!(
                "{}: the file changed while chips read it",
                requirement.path
            )]);
        }
        take(
            &requirement.path,
            format!("requirement: {}", requirement.path),
            &bytes,
        );

        let test_paths: BTreeSet<&str> = self
            .tests
            .places(id)
            .into_iter()
            .map(|(path, _)| path)
            .collect();
        for path in test_paths {
            let Some(bytes) = self.tests.file(path) else {
                return Err(vec![format!("{path}: the file with a test is not read")]);
            };
            take(path, format!("test: {path}"), bytes);
        }

        for file in &trace.files {
            let changed = || {
                vec![format!(
                    "{shown}: the file {} changed while chips read it",
                    file.path
                )]
            };
            let Ok(path) = self.disk.locate(&file.path) else {
                return Err(changed());
            };
            let Ok(bytes) = file_bytes(&path, LIMIT) else {
                return Err(changed());
            };
            if bytes.len() <= LIMIT && !sha_is(&bytes, &file.sha256) {
                return Err(changed());
            }
            let head = format!(
                "code: {}\nlines that the tests ran: {}",
                file.path,
                lines_text(&file.lines)
            );
            take(&file.path, head, &bytes);
        }

        if !wrong.is_empty() {
            wrong.sort();
            return Err(wrong.into_iter().map(|(_, line)| line).collect());
        }
        Ok(request_bytes(model, &texts))
    }
}

/// Whether the bytes have the fingerprint `expected`.
fn sha_is(bytes: &[u8], expected: &str) -> bool {
    sha256_hex(bytes).is_ok_and(|hex| hex == expected)
}

/// One text of the request: its head, a blank line, and the whole file. A file that is too large or
/// not UTF-8 gives the reason instead.
fn part_text(head: &str, bytes: &[u8]) -> Result<String, &'static str> {
    if bytes.len() > LIMIT {
        return Err("the file is larger than 1 MiB");
    }
    let file = std::str::from_utf8(bytes).map_err(|_| "the file is not UTF-8")?;
    Ok(format!("{head}\n\n{file}"))
}

/// The lines that ran, as the trace writes them: `4-6 9`.
fn lines_text(lines: &[(u64, u64)]) -> String {
    lines
        .iter()
        .map(|&(first, last)| {
            if first == last {
                first.to_string()
            } else {
                format!("{first}-{last}")
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_that_ran_are_written_as_the_trace_has_them() {
        assert_eq!(lines_text(&[(4, 6), (9, 9)]), "4-6 9");
        assert_eq!(lines_text(&[(1, 1), (2, 3)]), "1 2-3");
        assert_eq!(lines_text(&[]), "");
    }

    #[test]
    fn a_text_is_the_head_and_the_whole_file_and_a_file_that_is_not_text_is_refused() {
        assert_eq!(
            part_text("test: a.rs", b"\xef\xbb\xbfx\r\n").as_deref(),
            Ok("test: a.rs\n\n\u{feff}x\r\n")
        );
        assert_eq!(part_text("h", b"\xff"), Err("the file is not UTF-8"));
        let large = vec![b'a'; LIMIT + 1];
        assert_eq!(part_text("h", &large), Err("the file is larger than 1 MiB"));
        assert!(part_text("h", &large[..LIMIT]).is_ok());
    }
}
