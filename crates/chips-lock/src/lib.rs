//! The command `chips save <folder> <receipt>`: puts a receipt in the lock of `<folder>`, the folder
//! `chips.lock` with one file for each requirement. chips reads the whole lock before it writes, and
//! it writes nothing when anything is wrong.

mod lock;

use chips_core::{
    RECEIPT_MAX, check_document, file_bytes, open_regular, read_receipt, refusal_message,
    sha256_hex,
};
use chips_plugin::{Exit, Plugin};
use std::collections::HashSet;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips save <folder> <receipt>";

/// The plugin of `chips save`.
pub struct Save;

impl Plugin for Save {
    fn name(&self) -> &'static str {
        "save"
    }

    fn summary(&self) -> &'static str {
        "Put a receipt of today in the lock, the folder chips.lock, and print its path"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, receipt] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        let folder = Path::new(folder);
        // The list of day 9 comes first. When it has no list, its messages are the only ones.
        let rows = match chips_find::find(folder) {
            Ok(rows) => rows,
            Err(lines) => return report(err, &lines),
        };
        let ids: HashSet<&str> = rows.iter().map(|(id, _)| id.as_str()).collect();
        let new = new_receipt(Path::new(receipt));
        let target = new.as_ref().map_or("", |new| new.id.as_str());
        let lock = lock::inspect(folder, &ids, target);
        let mut wrong: Vec<String> = lock.problems.into_iter().map(|(_, line)| line).collect();
        let new = match new {
            Ok(new) => new,
            Err(line) => {
                wrong.push(line);
                return report(err, &wrong);
            }
        };
        if !wrong.is_empty() {
            return report(err, &wrong);
        }
        // Only a receipt for the words of today is saved.
        let Some((_, rel)) = rows.iter().find(|(id, _)| *id == new.id) else {
            writeln!(
                err,
                "requirement: the receipt is for a requirement that is not in the list"
            )?;
            return Ok(Exit::Fail);
        };
        let today = match open_regular(&folder.join(rel)).and_then(sha256_hex) {
            Ok(today) => today,
            Err(e) => return report(err, &[format!("{rel}: {e}")]),
        };
        if today != new.sha256 {
            writeln!(
                err,
                "requirement: the fingerprint is not that of the requirement as it is now"
            )?;
            return Ok(Exit::Fail);
        }
        let path = format!("chips.lock/{}.txt", new.id);
        // A save with no change writes nothing, so the date of the file stays.
        if lock.held.as_deref() != Some(new.bytes.as_slice())
            && let Err(e) = lock::write(folder, &new.id, &new.bytes)
        {
            return report(err, &[format!("{path}: {e}")]);
        }
        writeln!(out, "{path}")?;
        Ok(Exit::Pass)
    }
}

/// Writes each line on standard error, and ends with [`Exit::Error`], because there is no answer.
fn report(err: &mut dyn Write, lines: &[String]) -> io::Result<Exit> {
    for line in lines {
        writeln!(err, "{line}")?;
    }
    Ok(Exit::Error)
}

/// A receipt that `chips save` can put in the lock: its bytes, and the id and the fingerprint of its
/// requirement.
struct Receipt {
    /// The bytes of the file, as they are.
    bytes: Vec<u8>,
    /// The id of the requirement, such as `RQ-one-door`.
    id: String,
    /// The fingerprint of the requirement, as 64 lowercase hex digits.
    sha256: String,
}

/// Reads the receipt at `path`. The error is the line for standard error, when chips cannot read a
/// receipt from the file.
fn new_receipt(path: &Path) -> Result<Receipt, String> {
    let bytes = file_bytes(path, RECEIPT_MAX).map_err(|e| format!("{}: {e}", path.display()))?;
    let item = check_document(&bytes, RECEIPT_MAX)
        .and_then(|()| read_receipt(&bytes))
        .map_err(|refusal| refusal_message(path.display(), &refusal))?;
    let id = String::from_utf8_lossy(item.id).into_owned();
    let sha256 = String::from_utf8_lossy(item.requirement_sha256).into_owned();
    Ok(Receipt { bytes, id, sha256 })
}
