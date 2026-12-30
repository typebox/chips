//! The command `chips read <file>`: prints the id and the title of a requirement.

use crate::hash::open_regular;
use chips_core::{MAX_LEN, Refusal, read_requirement};
use chips_plugin::{Exit, Plugin};
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::Path;

/// The plugin of `chips read`.
pub struct ReadRequirement;

impl Plugin for ReadRequirement {
    fn name(&self) -> &'static str {
        "read"
    }

    fn summary(&self) -> &'static str {
        "Print the id and the title of a requirement"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: chips read <file>\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [file] = args else {
            writeln!(err, "chips: usage: chips read <file>")?;
            return Ok(Exit::Usage);
        };
        let path = Path::new(file);
        let text = match file_bytes(path, MAX_LEN) {
            Ok(text) => text,
            Err(e) => {
                writeln!(err, "{}: {e}", path.display())?;
                return Ok(Exit::Error);
            }
        };
        match read_requirement(&text) {
            Ok(req) => {
                out.write_all(req.id)?;
                out.write_all(b"  ")?;
                out.write_all(req.title)?;
                out.write_all(b"\n")?;
                Ok(Exit::Pass)
            }
            Err(refusal) => {
                writeln!(err, "{}", refusal_message(path, &refusal))?;
                Ok(Exit::Error)
            }
        }
    }
}

/// The bytes of the regular file at `path`. One byte more than `max` is read, so that a larger file
/// is seen as larger.
pub(crate) fn file_bytes(path: &Path, max: usize) -> io::Result<Vec<u8>> {
    let mut text = Vec::new();
    open_regular(path)?
        .take(max as u64 + 1)
        .read_to_end(&mut text)?;
    Ok(text)
}

/// The message on standard error for a requirement at `path` that chips refuses.
pub(crate) fn refusal_message(path: &Path, refusal: &Refusal) -> String {
    match refusal {
        Refusal::Line { line, reason } => format!("{}:{line}: {reason}", path.display()),
        Refusal::Document(reason) => format!("{}: {reason}", path.display()),
    }
}
