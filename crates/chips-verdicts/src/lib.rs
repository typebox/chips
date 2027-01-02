//! The command `chips verdicts <folder> <report>`: reads the report that a test tool wrote, and
//! prints the verdict of each requirement of the list of `chips tests`. chips runs no test, and it
//! is never the judge: the word on each line comes from the report.
//!
//! `chips check-run` uses [`verdicts`] too, so that both commands read the report in one way.

mod messages;
mod verdict;

use chips_plugin::{Exit, Plugin, report};
use chips_tests::Listing;
use messages::MAX_REPORT;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use verdict::Checked;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips verdicts <folder> <report>";

/// The plugin of `chips verdicts`.
pub struct Verdicts;

impl Plugin for Verdicts {
    fn name(&self) -> &'static str {
        "verdicts"
    }

    fn summary(&self) -> &'static str {
        "Print the verdict of each requirement, from the report of a test tool"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, file] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        // The list comes first. When it has no list, the report is not read.
        let listing = match chips_tests::list(Path::new(folder)) {
            Ok(listing) => listing,
            Err(lines) => return report(err, &lines),
        };
        let answer = match verdicts(&listing, Path::new(file)) {
            Ok(answer) => answer,
            Err(lines) => return report(err, &lines),
        };
        for (id, verdict) in &answer {
            match verdict {
                Verdict::Untested => writeln!(out, "{id}")?,
                Verdict::Pass => writeln!(out, "{id}  pass")?,
                Verdict::Fail(failures) => {
                    for failure in failures {
                        writeln!(
                            out,
                            "{id}  fail  {}:{}  {}",
                            failure.path, failure.line, failure.word
                        )?;
                    }
                }
            }
        }
        Ok(Exit::Pass)
    }
}

/// The verdict of one requirement, from the report of a test run.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// No test names the requirement, so the report cannot show it.
    Untested,
    /// Each test of the requirement passed.
    Pass,
    /// Each test that did not pass, in the order of the list.
    Fail(Vec<Failure>),
}

/// One test that did not pass: its place in the list, and the word of its verdict.
#[derive(Debug, PartialEq, Eq)]
pub struct Failure {
    /// The path of the file of the test, such as `features/house.feature`.
    pub path: String,
    /// The number of the line of the test, from 1.
    pub line: usize,
    /// The word of the verdict, in small letters, such as `skipped`.
    pub word: &'static str,
}

/// The verdict of each requirement of `listing`, in the order of the list, from the report in
/// `file`. The report is read once, and each file of the list is compared with it.
///
/// # Errors
///
/// The lines for standard error, when the report cannot be read or is not a report of the tool.
pub fn verdicts(listing: &Listing, file: &Path) -> Result<Vec<(String, Verdict)>, Vec<String>> {
    let shown = file.to_string_lossy();
    let bytes = match chips_core::file_bytes(file, MAX_REPORT) {
        Ok(bytes) => bytes,
        Err(e) => return Err(vec![format!("{shown}: cannot read the file: {e}")]),
    };
    let parsed = messages::read(&bytes).map_err(|refusal| vec![refusal.message(&shown)])?;
    let mut checked = Checked::new(&parsed, &listing.files);
    let answer = listing
        .requirements
        .iter()
        .map(|req| {
            let verdict = if req.tests.is_empty() {
                Verdict::Untested
            } else {
                let failures: Vec<Failure> = req
                    .tests
                    .iter()
                    .filter_map(|test| {
                        checked.test(&test.path, test.line).map(|word| Failure {
                            path: test.path.clone(),
                            line: test.line,
                            word: word.name(),
                        })
                    })
                    .collect();
                if failures.is_empty() {
                    Verdict::Pass
                } else {
                    Verdict::Fail(failures)
                }
            };
            (req.id.clone(), verdict)
        })
        .collect();
    Ok(answer)
}
