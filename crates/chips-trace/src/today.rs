//! The files of a folder as they are today, and how a trace differs from them. `chips check-trace`,
//! `chips graph`, `chips touched`, `chips audit-request` and `chips audit` all ask these questions,
//! so each one is answered here, and each file is read one time however many traces name it.
//! `chips trace` does not ask them: it makes a trace from the files of today.

use crate::paths::{Disk, Missing, read_counted};
use crate::trace_file::ReadTrace;
use chips_approvals::Tests;
use std::collections::{BTreeSet, HashMap};
use std::io;
use std::path::Path;

/// What chips found for one path of the folder today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Look {
    /// A regular file: its SHA-256 and its number of lines.
    Read {
        /// The SHA-256 of the file, as 64 lowercase hex digits.
        sha256: String,
        /// The number of lines. A last line with no line end counts too.
        lines: u64,
    },
    /// Not a regular file that chips can use, with the words of why, such as `it is not there`.
    Gone(&'static str),
    /// The disk does not say what is there, or the file cannot be read. These are the words after
    /// the path, and such a path is no answer at all.
    Unclear(String),
}

/// The files of one folder as they are now. Each path is looked at one time.
pub struct Today {
    /// The folder, with the listings that the disk gives for it.
    disk: Disk,
    /// What was found for each path that was asked for, by its path with `/` between its parts.
    looked: HashMap<String, Look>,
}

impl Today {
    /// The files below `folder`, with nothing read yet.
    pub fn new(folder: &Path) -> Today {
        Today {
            disk: Disk::new(folder),
            looked: HashMap::new(),
        }
    }

    /// What the path `rel` is today, read the first time that it is asked for.
    pub fn look(&mut self, rel: &str) -> &Look {
        if !self.looked.contains_key(rel) {
            let look = self.read(rel);
            self.looked.insert(rel.to_string(), look);
        }
        &self.looked[rel]
    }

    /// Reads the path `rel` on the disk, without the cache.
    fn read(&mut self, rel: &str) -> Look {
        match self.disk.locate(rel) {
            Err(Missing::Unreadable(e)) => Look::Unclear(format!("cannot read the file: {e}")),
            Err(missing) => Look::Gone(missing.words()),
            Ok(path) => match read_counted(&path) {
                Ok((sha256, lines)) => Look::Read { sha256, lines },
                Err(e) => Look::Unclear(format!("cannot read the file: {e}")),
            },
        }
    }
}

/// The lines for the files of the traces that chips cannot read: `<path>: <words>`, one for each
/// path, in the order of the bytes of the paths. An empty list means that each file can be read.
pub fn unclear_lines<'t>(
    today: &mut Today,
    traces: impl IntoIterator<Item = &'t ReadTrace>,
) -> Vec<String> {
    let paths: BTreeSet<&str> = traces
        .into_iter()
        .flat_map(|trace| trace.files.iter().map(|file| file.path.as_str()))
        .collect();
    let mut unclear = Vec::new();
    for path in paths {
        if let Look::Unclear(words) = today.look(path) {
            unclear.push(format!("{path}: {words}"));
        }
    }
    unclear
}

/// How a trace differs from today. `lines` are the reasons that it is not current, in the words of
/// `chips check-trace`. `unclear` are the files that chips cannot read, and then there is no answer.
#[derive(Debug, Default)]
pub struct Difference {
    /// Each reason that the trace is not current, in the order that it was found.
    pub lines: Vec<String>,
    /// Each file of the trace that cannot be read, with its path first.
    pub unclear: Vec<String>,
}

/// Compares a trace with today: its requirement, its tests and its files. `listed` says whether the
/// requirement is in the list. A requirement that is not listed has no tests to compare.
///
/// # Errors
///
/// The error of the fingerprint of the tests.
pub fn compare(
    trace: &ReadTrace,
    listed: bool,
    tests: &Tests,
    today: &mut Today,
) -> io::Result<Difference> {
    let mut diff = Difference::default();
    if !listed {
        diff.lines
            .push("requirement: the requirement is not in the list any more".to_string());
    } else if tests.fingerprint(&trace.requirement)? != trace.tests_sha256 {
        diff.lines
            .push("tests: they changed after the trace".to_string());
    }
    for file in &trace.files {
        match today.look(&file.path) {
            Look::Unclear(words) => diff.unclear.push(format!("{}: {words}", file.path)),
            Look::Gone(words) => diff.lines.push(format!("file: {}: {words}", file.path)),
            Look::Read { sha256, .. } if *sha256 == file.sha256 => {}
            Look::Read { .. } => diff
                .lines
                .push(format!("file: {}: it changed after the trace", file.path)),
        }
    }
    Ok(diff)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace_file::TraceFile;
    use std::fs;

    /// A trace of `requirement` that names each of `paths` with one line that ran.
    fn trace(paths: &[&str]) -> ReadTrace {
        ReadTrace {
            requirement: "RQ-one-door".to_string(),
            tests_sha256: String::new(),
            files: paths
                .iter()
                .map(|path| TraceFile {
                    path: path.to_string(),
                    sha256: String::new(),
                    lines: vec![(1, 1)],
                })
                .collect(),
        }
    }

    #[test]
    fn a_missing_file_of_a_trace_is_no_unclear_line_and_a_readable_one_is_none_either() {
        // A missing file is `Gone`, which the commands report as a difference, and not as a file
        // that chips cannot read. So the unclear lines are empty here.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/today-tests/unclear");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/a.rs"), b"x\n").unwrap();
        let mut today = Today::new(&root);
        let first = trace(&["src/b.rs", "src/a.rs"]);
        let second = trace(&["src/b.rs", "src/c.rs"]);
        assert!(unclear_lines(&mut today, [&first, &second]).is_empty());
    }
}
