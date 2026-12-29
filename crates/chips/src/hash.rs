//! The command `chips hash <file>`: prints the SHA-256 of the exact bytes of a file.

use chips_core::sha256_hex;
use chips_plugin::{Exit, Plugin};
use std::fs::{self, File};
use std::io::{self, Write};
use std::{ffi::OsString, path::Path};

/// The plugin of `chips hash`.
pub struct Hash;

impl Plugin for Hash {
    fn name(&self) -> &'static str {
        "hash"
    }

    fn summary(&self) -> &'static str {
        "Print the SHA-256 of the exact bytes of a file"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        let file = match args {
            [arg] if arg == "--help" => {
                writeln!(out, "Usage: chips hash <file>\n\n{}", self.summary())?;
                return Ok(Exit::Pass);
            }
            [file] => file,
            _ => {
                writeln!(err, "chips: usage: chips hash <file>")?;
                return Ok(Exit::Usage);
            }
        };
        let path = Path::new(file);
        match fingerprint_of(path) {
            Ok(hash) => {
                writeln!(out, "{hash}")?;
                Ok(Exit::Pass)
            }
            Err(e) => {
                writeln!(err, "chips: cannot read {}: {e}", path.display())?;
                Ok(Exit::Error)
            }
        }
    }
}

/// The SHA-256 of the file at `path`. Only a regular file, or a link to one, has one.
pub fn fingerprint_of(path: &Path) -> io::Result<String> {
    open_regular(path).and_then(sha256_hex)
}

/// Opens the file at `path`, when it is a regular file or a link to one. Any other file is refused
/// before it is opened.
pub fn open_regular(path: &Path) -> io::Result<File> {
    // The check comes before the open, because opening a pipe or a device can wait for data that
    // never comes.
    match fs::metadata(path) {
        Ok(meta) if meta.is_file() => File::open(path),
        Ok(_) => Err(io::Error::other("not a regular file")),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_is_refused_at_once_and_nothing_is_read() {
        // A device has no fixed bytes. Reading /dev/zero would never end, so the test would hang.
        let device = if cfg!(windows) { "NUL" } else { "/dev/zero" };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = Hash.run(&[device.into()], &mut out, &mut err).unwrap();
        assert_eq!(exit, Exit::Error);
        assert!(out.is_empty());
    }
}
