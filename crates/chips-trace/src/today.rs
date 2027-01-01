//! The files of a folder as they are today, and how a trace differs from them. `chips check-trace`
//! and `chips graph` both ask these questions, so each one is answered here, and each file is read
//! one time however many traces name it.

use crate::paths::{Disk, Missing, read_counted};
use crate::trace_file::ReadTrace;
use chips_approvals::Tests;
use std::collections::HashMap;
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
