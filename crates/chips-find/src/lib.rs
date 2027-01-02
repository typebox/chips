//! The command `chips find <folder>`: prints the id and the path of each requirement below the
//! folder `docs` of `<folder>`. When a file is wrong, it prints nothing and names each wrong file.

mod walk;

pub use walk::{Document, Problem, Row, documents, find, list};

use chips_plugin::{Exit, Plugin, report};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The plugin of `chips find`.
pub struct Find;

impl Plugin for Find {
    fn name(&self) -> &'static str {
        "find"
    }

    fn summary(&self) -> &'static str {
        "Print the id and the path of each requirement below a folder"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: chips find <folder>\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder] = args else {
            writeln!(err, "chips: usage: chips find <folder>")?;
            return Ok(Exit::Usage);
        };
        match walk::find(Path::new(folder)) {
            Ok(rows) => {
                for row in rows {
                    writeln!(out, "{}  {}", row.id, row.path)?;
                }
                Ok(Exit::Pass)
            }
            Err(lines) => report(err, &lines),
        }
    }
}
