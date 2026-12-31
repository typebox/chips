//! The command `chips verdicts <folder> <report>`: reads the report that a test tool wrote, and
//! prints the verdict of each requirement of the list of `chips tests`. chips runs no test, and it
//! is never the judge: the word on each line comes from the report.

mod messages;
mod verdict;

use chips_plugin::{Exit, Plugin, report};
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
        let shown = file.to_string_lossy();
        let bytes = match chips_core::file_bytes(Path::new(file), MAX_REPORT) {
            Ok(bytes) => bytes,
            Err(e) => {
                let line = format!("{shown}: cannot read the file: {e}");
                return report(err, &[line]);
            }
        };
        let parsed = match messages::read(&bytes) {
            Ok(parsed) => parsed,
            Err(refusal) => return report(err, &[refusal.message(&shown)]),
        };
        let mut checked = Checked::new(&parsed, &listing.files);
        for req in &listing.requirements {
            if req.tests.is_empty() {
                writeln!(out, "{}", req.id)?;
                continue;
            }
            let mut failed = false;
            for test in &req.tests {
                if let Some(word) = checked.test(&test.path, test.line) {
                    failed = true;
                    writeln!(
                        out,
                        "{}  fail  {}:{}  {}",
                        req.id,
                        test.path,
                        test.line,
                        word.name()
                    )?;
                }
            }
            if !failed {
                writeln!(out, "{}  pass", req.id)?;
            }
        }
        Ok(Exit::Pass)
    }
}
