//! The command `chips hash-list <file>...`: prints the SHA-256 of a list with one line for each file.

use crate::hash::fingerprint_of;
use chips_core::{list_line, list_of, sha256_hex};
use chips_plugin::{Exit, Plugin};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The plugin of `chips hash-list`.
pub struct HashList;

impl Plugin for HashList {
    fn name(&self) -> &'static str {
        "hash-list"
    }

    fn summary(&self) -> &'static str {
        "Print the SHA-256 of a list with the fingerprint and the name of each file"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(
                out,
                "Usage: chips hash-list <file>...\n\n{}",
                self.summary()
            )?;
            return Ok(Exit::Pass);
        }
        // Every name is checked before the first file is read.
        let mut names: Vec<&str> = Vec::new();
        for arg in args {
            match arg.to_str() {
                Some(name) if takes(name) && !names.contains(&name) => names.push(name),
                _ => return usage(err),
            }
        }
        if names.is_empty() {
            return usage(err);
        }
        let mut rows = Vec::new();
        for name in names {
            match fingerprint_of(Path::new(name)) {
                Ok(hash) => rows.push((name, hash)),
                Err(e) => {
                    writeln!(err, "chips: cannot read {name}: {e}")?;
                    return Ok(Exit::Error);
                }
            }
        }
        // The order of the bytes of the names. Names are unique, so the order is one order.
        rows.sort_by(|a, b| a.0.cmp(b.0));
        let files: Vec<(&str, &str)> = rows
            .iter()
            .map(|(name, hash)| (hash.as_str(), *name))
            .collect();
        let list =
            list_of(&files).ok_or_else(|| io::Error::other("cannot make a line of the list"))?;
        writeln!(out, "{}", sha256_hex(&list[..])?)?;
        Ok(Exit::Pass)
    }
}

/// Whether a name can be a line of the list. The fingerprint is a placeholder, because only the
/// name decides.
fn takes(name: &str) -> bool {
    let mut line = vec![0; 64 + name.len() + 3];
    list_line(&[b'0'; 64], name.as_bytes(), &mut line).is_some()
}

fn usage(err: &mut dyn Write) -> io::Result<Exit> {
    writeln!(err, "chips: usage: chips hash-list <file>...")?;
    Ok(Exit::Usage)
}
