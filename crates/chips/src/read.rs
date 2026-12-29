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
        // One byte more than the largest file is read, so that a larger file is seen as larger.
        let mut text = Vec::new();
        let read = open_regular(path)
            .and_then(|opened| opened.take(MAX_LEN as u64 + 1).read_to_end(&mut text));
        if let Err(e) = read {
            writeln!(err, "{}: {e}", path.display())?;
            return Ok(Exit::Error);
        }
        match read_requirement(&text) {
            Ok(req) => {
                out.write_all(req.id)?;
                out.write_all(b"  ")?;
                out.write_all(req.title)?;
                out.write_all(b"\n")?;
                Ok(Exit::Pass)
            }
            Err(Refusal::Line { line, reason }) => {
                writeln!(err, "{}:{line}: {reason}", path.display())?;
                Ok(Exit::Error)
            }
            Err(Refusal::Document(reason)) => {
                writeln!(err, "{}: {reason}", path.display())?;
                Ok(Exit::Error)
            }
        }
    }
}
