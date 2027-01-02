//! What both commands read from the folder: the requirements, their tests and their traces. The
//! tests are read once, for the list of the tests, and their bytes are kept with it. The
//! requirement and the files of the traces are read again for each request, and their bytes are
//! compared with the fingerprints of the list and of the trace before they are used.

use crate::request::request_bytes;
use chips_approvals::{Tests, read_tests};
use chips_core::{file_bytes, sha256_hex};
use chips_find::Row;
use chips_tests::Finder;
use chips_trace::{Disk, ReadTrace, Today, compare, read_folder, runs_text, unclear_lines};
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
    /// What each file of the folder is today. `chips check-trace`, `chips graph` and `chips touched`
    /// ask the same questions, and so do the audits. `chips trace` makes a trace and does not ask.
    today: Today,
    /// Where each file of the folder is on the disk. It finds a path part by part, and never
    /// follows a link.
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
        let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
        let tests = read_tests(folder, &ids, finders)?;
        let traces_map = read_folder(traces)?;
        // The rows come from one check of `chips find`, so each one has its disk path and its
        // fingerprint from the same read.
        let requirements = rows
            .iter()
            .map(|row| {
                let requirement = Requirement {
                    path: row.path.clone(),
                    disk: row.disk.clone(),
                    sha256: row.sha256.clone(),
                };
                (row.id.clone(), requirement)
            })
            .collect();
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
    /// there and be current, and each file of the request must be UTF-8 and at most 1 MiB. All the
    /// reasons of an old trace are one line, and each wrong file is one line.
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
        // The reasons are one line, in the order that they were found, so that a trace that is
        // old for two reasons still has one line.
        if !diff.lines.is_empty() {
            return Err(vec![format!("{shown}: {}", diff.lines.join("; "))]);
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

        // The bytes of a test file are the ones that the fingerprint of the tests was made from.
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
                runs_text(&file.lines)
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const ID: &str = "RQ-one-door";
    const REQUIREMENT: &str =
        "---\nid: RQ-one-door\ntitle: A Door\n---\nThe door opens with the key.\n";
    const FEATURE: &str = "Feature: The house\n\n  @RQ-one-door\n  Scenario: 0\n    Given a door\n";
    const CODE: &[u8] = b"pub fn is_good(key: &str) -> bool {\n    key == \"blue\"\n}\n";

    /// A folder below the target folder of this build, with the requirement, its test and its code,
    /// and a trace that has their fingerprints. Each test has a folder of its own, because the tests
    /// run at the same time. It is made empty first, because an earlier run can leave files there.
    fn fixture(name: &str) -> PathBuf {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/audit-tests")
            .join(name);
        let _ = fs::remove_dir_all(&root);
        for dir in ["docs/requirements", "features", "src", "traces"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(root.join("docs/requirements/RQ-one-door.md"), REQUIREMENT).unwrap();
        fs::write(root.join("features/door.feature"), FEATURE).unwrap();
        fs::write(root.join("src/door.rs"), CODE).unwrap();
        // The trace has the fingerprints of the texts as they are now.
        let ids: HashSet<&str> = [ID].into_iter().collect();
        let tests = read_tests(&root, &ids, &[chips_tests::tests_for])
            .ok()
            .unwrap();
        let tests_sha = tests.fingerprint(ID).unwrap();
        let code_sha = sha256_hex(CODE).unwrap();
        let trace = format!(
            "trace: 1\nrequirement: {ID}\ntests-sha256: {tests_sha}\nfile: src/door.rs\nfile-sha256: {code_sha}\nlines: 1\n"
        );
        fs::write(root.join("traces/RQ-one-door.txt"), trace).unwrap();
        root
    }

    /// The folders of `root`, for the one requirement, with the finder of the Gherkin tests.
    fn folders_of(root: &Path) -> Folders {
        let rows = chips_find::find(root).ok().unwrap();
        Folders::new(root, &root.join("traces"), &[chips_tests::tests_for], &rows)
            .ok()
            .unwrap()
    }

    #[test]
    fn a_test_and_a_code_file_that_changed_give_one_line_with_both_reasons() {
        let root = fixture("both-changed");
        // The files change after the trace was made, and before the folders are read.
        fs::write(
            root.join("features/door.feature"),
            FEATURE.replace("a door", "a house"),
        )
        .unwrap();
        fs::write(
            root.join("src/door.rs"),
            b"pub fn is_good() -> bool { true }\n",
        )
        .unwrap();
        let mut folders = folders_of(&root);
        let trace = root
            .join("traces/RQ-one-door.txt")
            .to_string_lossy()
            .into_owned();
        let lines = folders.request(ID, "m").err().unwrap();
        assert_eq!(
            lines,
            vec![format!(
                "{}/{ID}.txt: tests: they changed after the trace; file: src/door.rs: it changed after the trace",
                root.join("traces").to_string_lossy()
            )],
            "{trace}"
        );
    }

    #[test]
    fn a_code_file_that_changes_after_the_first_read_is_refused_by_its_fingerprint() {
        let root = fixture("code-after-read");
        let mut folders = folders_of(&root);
        // The first request reads the trace's files, and they are current then.
        assert!(folders.request(ID, "m").is_ok());
        // Today keeps its first look at the file, so only the second read can see the change.
        fs::write(
            root.join("src/door.rs"),
            b"pub fn is_good() -> bool { true }\n",
        )
        .unwrap();
        let lines = folders.request(ID, "m").err().unwrap();
        assert_eq!(
            lines,
            vec![format!(
                "{}/{ID}.txt: the file src/door.rs changed while chips read it",
                root.join("traces").to_string_lossy()
            )]
        );
    }

    #[test]
    fn a_requirement_that_changes_after_the_first_read_is_refused_by_its_fingerprint() {
        let root = fixture("requirement-after-read");
        let mut folders = folders_of(&root);
        // request() reads the requirement again, and only the fingerprint of the list shows the change.
        assert!(folders.request(ID, "m").is_ok());
        fs::write(
            root.join("docs/requirements/RQ-one-door.md"),
            REQUIREMENT.replace("key", "lock"),
        )
        .unwrap();
        let lines = folders.request(ID, "m").err().unwrap();
        assert_eq!(
            lines,
            vec![
                "docs/requirements/RQ-one-door.md: the file changed while chips read it"
                    .to_string()
            ]
        );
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
