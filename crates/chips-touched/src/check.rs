//! Compares the diff with the folder before the change. Each file is looked at in the order of the
//! diff, and each old line is compared with the file, so a change that does not fit the folder is
//! refused before any answer. The bytes of each file are kept, for the lines that the change touches.

use crate::form::{File, Kind, Sign, Wrong, cursor, lines_of};
use chips_core::open_regular;
use chips_trace::{Disk, Missing};
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

/// Checks each file of the diff against the folder, and gives the bytes of each file before the
/// change, in the order of the diff. A new file has no bytes before the change.
///
/// # Errors
///
/// The first line of the diff that does not fit the folder, with its number.
pub fn check(folder: &Path, files: &[File<'_>]) -> Result<Vec<Vec<u8>>, Wrong> {
    let mut disk = Disk::new(folder);
    let mut befores = Vec::with_capacity(files.len());
    for file in files {
        let bytes = match file.kind {
            Kind::New => {
                name_is_free(folder, &file.path).map_err(|reason| Wrong::at(file.plus, reason))?;
                Vec::new()
            }
            Kind::Changed | Kind::Removed => read_before(&mut disk, &file.path)
                .map_err(|reason| Wrong::at(file.minus, reason))?,
        };
        check_file(file, &lines_of(&bytes))?;
        befores.push(bytes);
    }
    Ok(befores)
}

/// Compares the old lines of one file with its lines before the change. A removed file must have
/// each of its lines in the diff.
fn check_file(file: &File<'_>, lines: &[&[u8]]) -> Result<(), Wrong> {
    let len = lines.len() as u64;
    let mut covered = 0;
    for hunk in &file.hunks {
        if hunk.old_count == 0 && hunk.old_first > len {
            return Err(Wrong::at(
                hunk.line,
                "the hunk starts after the end of the file",
            ));
        }
        let mut old = cursor(hunk);
        for body in &hunk.body {
            if body.sign == Sign::New {
                continue;
            }
            if old > len {
                return Err(Wrong::at(
                    body.line,
                    "the line is after the end of the file",
                ));
            }
            if lines[(old - 1) as usize] != body.text {
                return Err(Wrong::at(
                    body.line,
                    "the line is not the same as in the file",
                ));
            }
            old += 1;
            covered += 1;
        }
    }
    if file.kind == Kind::Removed && covered < len {
        return Err(Wrong::at(
            file.minus,
            "the file has a line that is not in the diff",
        ));
    }
    Ok(())
}

/// Reads a file of the folder that the change changes or removes. It must be a regular file with
/// exactly this path, and it must be readable.
fn read_before(disk: &mut Disk, rel: &str) -> Result<Vec<u8>, String> {
    let path = disk.locate(rel).map_err(|missing| match missing {
        Missing::Unreadable(e) => format!("the disk does not say what is there: {e}"),
        other => other.words().to_string(),
    })?;
    let mut file = open_regular(&path).map_err(|e| format!("cannot read the file: {e}"))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|e| format!("cannot read the file: {e}"))?;
    Ok(bytes)
}

/// Whether nothing of the folder has the path of a new file. Each part that is there must be a
/// folder, and the last part must not be there at all. A name with other capitals is another name.
fn name_is_free(folder: &Path, rel: &str) -> Result<(), String> {
    let parts: Vec<&str> = rel.split('/').collect();
    let mut at = folder.to_path_buf();
    for (index, part) in parts.iter().enumerate() {
        let last = index + 1 == parts.len();
        let entries = match fs::read_dir(&at) {
            Ok(entries) => entries,
            // A folder that is not there has no part of the path in it.
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("the disk does not say what is there: {e}")),
        };
        let mut found = false;
        for entry in entries {
            let entry = entry.map_err(|e| format!("the disk does not say what is there: {e}"))?;
            if entry.file_name() == OsStr::new(part) {
                found = true;
                break;
            }
        }
        if !found {
            return Ok(());
        }
        let next = at.join(part);
        let meta = fs::symlink_metadata(&next)
            .map_err(|e| format!("the disk does not say what is there: {e}"))?;
        if meta.file_type().is_symlink() {
            return Err("a link of this name is there".to_string());
        }
        if last {
            return Err("something of this name is there".to_string());
        }
        if !meta.is_dir() {
            return Err("a part of its path is not a folder".to_string());
        }
        at = next;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder for one test, below the target folder of this build. It is made empty first.
    fn test_folder(name: &str) -> std::path::PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/touched-tests")
            .join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("src")).unwrap();
        fs::write(folder.join("src/door.rs"), b"x\n").unwrap();
        folder
    }

    #[test]
    fn a_new_file_needs_a_name_that_is_not_there_and_parts_that_are_folders() {
        let root = test_folder("new-name");
        assert!(name_is_free(&root, "src/key.rs").is_ok());
        assert!(name_is_free(&root, "docs/new/key.rs").is_ok());
        assert!(name_is_free(&root, "src/door.rs").is_err());
        assert!(name_is_free(&root, "src").is_err());
        assert!(name_is_free(&root, "src/door.rs/x").is_err());
        // A name with other capitals is another name, as the puzzle says.
        assert!(name_is_free(&root, "src/Door.rs").is_ok());
    }
}
