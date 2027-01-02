//! The commands of day 25. `chips audit-request <folder> <traces> <id> <model>` prints the request
//! that asks a model for a reason to doubt one requirement, its tests and its code. Between the two
//! commands, `chips ask` of day 24 sends the request and keeps the record. `chips audit <folder>
//! <traces> <audits>` then says what the records say: missing, old, unclear, `no flag`, or one line
//! for each flag. A flag is a question for a person, and no gate reads an audit.
//!
//! The request is the file that `chips ask` sends, so a record can be checked with common tools.
//! chips does not judge the reply: it only says whether the text of the reply has one of two forms.

mod audit;
mod folders;
mod question;
mod request;

use chips_plugin::{Exit, Plugin, report};
use chips_tests::Finder;
use folders::Folders;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line of `chips audit-request`, as the help and the usage show them.
const REQUEST_USAGE: &str = "chips audit-request <folder> <traces> <id> <model>";

/// The words of the command line of `chips audit`.
const AUDIT_USAGE: &str = "chips audit <folder> <traces> <audits>";

/// The plugin of `chips audit-request`. It holds the finders of the build, which are the second parts
/// of the commands that find tests.
pub struct AuditRequest<'a> {
    /// The second parts of the commands that find tests, in the order of the build.
    pub finders: &'a [Finder],
}

impl Plugin for AuditRequest<'_> {
    fn name(&self) -> &'static str {
        "audit-request"
    }

    fn summary(&self) -> &'static str {
        "Print the request that asks a model for a reason to doubt that the code and the tests keep one requirement"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {REQUEST_USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, traces, id, model] = args else {
            writeln!(err, "chips: usage: {REQUEST_USAGE}")?;
            return Ok(Exit::Usage);
        };
        // The two words are checked before any file is read.
        let Some(id) = id
            .to_str()
            .filter(|text| chips_core::is_id(text.as_bytes()))
        else {
            writeln!(err, "id: the word is not the form of an id")?;
            return Ok(Exit::Usage);
        };
        let Some(model) = model.to_str().filter(|text| request::is_model(text)) else {
            writeln!(err, "model: the word is not the form of a model")?;
            return Ok(Exit::Usage);
        };
        request_command(
            Path::new(folder),
            Path::new(traces),
            id,
            model,
            self.finders,
            out,
            err,
        )
    }
}

/// The plugin of `chips audit`. It holds the finders of the build, as `chips audit-request` does.
pub struct Audit<'a> {
    /// The second parts of the commands that find tests, in the order of the build.
    pub finders: &'a [Finder],
}

impl Plugin for Audit<'_> {
    fn name(&self) -> &'static str {
        "audit"
    }

    fn summary(&self) -> &'static str {
        "Print what the audits say about each requirement: missing, old, unclear, no flag, or each flag"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {AUDIT_USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, traces, audits] = args else {
            writeln!(err, "chips: usage: {AUDIT_USAGE}")?;
            return Ok(Exit::Usage);
        };
        audit::run(
            Path::new(folder),
            Path::new(traces),
            Path::new(audits),
            self.finders,
            out,
            err,
        )
    }
}

/// Runs `chips audit-request` after its words are checked. It checks the steps of the puzzle in their
/// order, and the first one that is wrong ends the command with 3.
fn request_command(
    folder: &Path,
    traces: &Path,
    id: &str,
    model: &str,
    finders: &[Finder],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    let rows = match chips_find::find(folder) {
        Ok(rows) => rows,
        Err(lines) => return report(err, &lines),
    };
    if !rows.iter().any(|row| row.id == id) {
        writeln!(
            err,
            "{id}: there is no requirement with this id in the list"
        )?;
        return Ok(Exit::Error);
    }
    let mut folders = match Folders::new(folder, traces, finders, &rows) {
        Ok(folders) => folders,
        Err(lines) => return report(err, &lines),
    };
    let unclear = folders.unreadable([id]);
    if !unclear.is_empty() {
        return report(err, &unclear);
    }
    match folders.request(id, model) {
        Ok(bytes) => {
            out.write_all(&bytes)?;
            Ok(Exit::Pass)
        }
        Err(lines) => report(err, &lines),
    }
}
