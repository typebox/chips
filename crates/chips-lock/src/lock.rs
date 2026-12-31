//! Reads the lock of a folder, for `chips save` and `chips gate`, and writes one receipt into it.

use chips_core::{
    RECEIPT_MAX, Refusal, check_document, file_bytes, is_id, read_receipt, refusal_message,
};
use std::collections::{BTreeMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// What the lock of a folder holds, as `chips save` and `chips gate` read it.
pub struct Lock {
    /// Each wrong file, with the path that it starts with, and its line for standard error. The
    /// list is sorted by the bytes of the path, and then by the bytes of the line, so two lines with
    /// one path come in one order.
    pub problems: Vec<(String, String)>,
    /// Each receipt that chips reads with no problem, by the id of its requirement.
    pub receipts: BTreeMap<String, Stored>,
    /// The path of each signature that is a regular file with its receipt next to it, by the id of
    /// the receipt. `read_lock` does not open these: a caller that needs one opens it.
    pub signatures: BTreeMap<String, PathBuf>,
}

/// A receipt of the lock, with the values that a receipt holds.
pub struct Stored {
    /// The bytes of the file, as they are.
    pub bytes: Vec<u8>,
    /// The SHA-256 of the requirement, as 64 lowercase hex digits.
    pub requirement_sha256: String,
    /// The SHA-256 of the build, as 64 lowercase hex digits.
    pub build_sha256: String,
}

/// Reads the whole lock of `folder`. `ids` holds the ids of the list. A folder with no lock has no
/// problem. The receipts are read, and the signatures are only named.
pub fn read_lock(folder: &Path, ids: &HashSet<&str>) -> Lock {
    let mut lock = Lock {
        problems: Vec::new(),
        receipts: BTreeMap::new(),
        signatures: BTreeMap::new(),
    };
    fill(folder, ids, &mut lock);
    // Every way that `fill` ends comes here, so the problems are in one order for each one.
    lock.problems.sort();
    lock
}

/// Reads the lock of `folder` into `lock`. Each `return` of this function is one way for the read
/// to end, and [`read_lock`] sorts the problems after each one.
fn fill(folder: &Path, ids: &HashSet<&str>, lock: &mut Lock) {
    // When the folder cannot be read, chips does not know whether there is a lock.
    let entries: Vec<OsString> = match fs::read_dir(folder).and_then(|listing| {
        listing
            .map(|entry| entry.map(|entry| entry.file_name()))
            .collect()
    }) {
        Ok(entries) => entries,
        Err(e) => {
            let line = format!(
                "chips.lock: cannot read the folder {}: {e}",
                folder.display()
            );
            lock.problems.push(("chips.lock".into(), line));
            return;
        }
    };
    // A name that is `Chips.lock` is wrong, because some computers treat it as `chips.lock`. A name
    // with a dot or a space at its end is wrong too, because Windows drops that end.
    for name in &entries {
        let Some(text) = name.to_str() else {
            continue;
        };
        if text == "chips.lock" {
            continue;
        }
        if text.eq_ignore_ascii_case("chips.lock") {
            let line = format!("{text}: the name must be chips.lock, in small letters");
            lock.problems.push((text.to_string(), line));
        } else if text
            .trim_end_matches(['.', ' '])
            .eq_ignore_ascii_case("chips.lock")
        {
            let line =
                format!("{text}: the name ends with a dot or a space, so it is not chips.lock");
            lock.problems.push((text.to_string(), line));
        }
    }
    // Only the name exactly as it is decides whether there is a lock.
    if !entries.iter().any(|name| name == "chips.lock") {
        return;
    }
    let path = folder.join("chips.lock");
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_symlink() => {
            let line = "chips.lock: is a link, and chips does not follow a link";
            lock.problems.push(("chips.lock".into(), line.into()));
            return;
        }
        Ok(meta) if !meta.is_dir() => {
            lock.problems
                .push(("chips.lock".into(), "chips.lock: is not a folder".into()));
            return;
        }
        Ok(_) => {}
        Err(e) => {
            let line = format!("chips.lock: cannot read: {e}");
            lock.problems.push(("chips.lock".into(), line));
            return;
        }
    }
    let listing = match fs::read_dir(&path) {
        Ok(listing) => listing,
        Err(e) => {
            let line = format!("chips.lock: cannot read the folder: {e}");
            lock.problems.push(("chips.lock".into(), line));
            return;
        }
    };
    let mut items = Vec::new();
    for entry in listing {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                let line = format!("chips.lock: cannot read a name: {e}");
                lock.problems.push(("chips.lock".into(), line));
                continue;
            }
        };
        let raw = entry.file_name();
        // A name that starts with a dot is not looked at.
        if raw.as_encoded_bytes().first() == Some(&b'.') {
            continue;
        }
        match raw.to_str() {
            None => {
                let line = "chips.lock: a name in the lock is not UTF-8";
                lock.problems.push(("chips.lock".into(), line.into()));
            }
            Some(name) if name.chars().any(char::is_control) => {
                let line = "chips.lock: a name in the lock has a control character";
                lock.problems.push(("chips.lock".into(), line.into()));
            }
            Some(name) => items.push((name.to_string(), entry.path())),
        }
    }
    let names: HashSet<&str> = items.iter().map(|(name, _)| name.as_str()).collect();
    for (name, file) in &items {
        let rel = format!("chips.lock/{name}");
        check_entry(lock, &rel, name, file, &names, ids);
    }
}

/// Checks one file of the lock. `rel` is its path, `name` its name, and `names` the names of all
/// files of the lock. A good receipt is kept in `lock.receipts`, and a signature is named in
/// `lock.signatures`.
fn check_entry(
    lock: &mut Lock,
    rel: &str,
    name: &str,
    file: &Path,
    names: &HashSet<&str>,
    ids: &HashSet<&str>,
) {
    let (id, is_receipt) = if let Some(id) = name.strip_suffix(".txt.sig") {
        (id, false)
    } else if let Some(id) = name.strip_suffix(".txt") {
        (id, true)
    } else {
        return refuse(lock, rel, "the name is not <id>.txt or <id>.txt.sig");
    };
    if !is_id(id.as_bytes()) {
        return refuse(lock, rel, "the name has no requirement id");
    }
    if !ids.contains(id) {
        return refuse(lock, rel, "no requirement of the list has this id");
    }
    let meta = match fs::symlink_metadata(file) {
        Ok(meta) => meta,
        Err(e) => return refuse(lock, rel, &format!("cannot read: {e}")),
    };
    if meta.is_symlink() {
        return refuse(lock, rel, "is a link, and chips does not follow a link");
    }
    if !meta.is_file() {
        return refuse(lock, rel, "is not a regular file");
    }
    // A signature is not opened here. It needs its receipt next to it, and nothing else.
    if !is_receipt {
        if !names.contains(format!("{id}.txt").as_str()) {
            return refuse(lock, rel, &format!("its receipt {id}.txt is not there"));
        }
        lock.signatures.insert(id.to_string(), file.to_path_buf());
        return;
    }
    let bytes = match file_bytes(file, RECEIPT_MAX) {
        Ok(bytes) => bytes,
        Err(e) => return refuse(lock, rel, &format!("cannot read the file: {e}")),
    };
    let checked = check_document(&bytes, RECEIPT_MAX).and_then(|()| {
        let item = read_receipt(&bytes)?;
        if item.id != id.as_bytes() {
            return Err(Refusal::Document("the receipt is for another requirement"));
        }
        Ok((
            String::from_utf8_lossy(item.requirement_sha256).into_owned(),
            String::from_utf8_lossy(item.build_sha256).into_owned(),
        ))
    });
    match checked {
        Err(refusal) => lock
            .problems
            .push((rel.to_string(), refusal_message(rel, &refusal))),
        Ok((requirement_sha256, build_sha256)) => {
            let stored = Stored {
                bytes,
                requirement_sha256,
                build_sha256,
            };
            lock.receipts.insert(id.to_string(), stored);
        }
    }
}

/// Records a wrong file. The line starts with its path, a colon and a space.
fn refuse(lock: &mut Lock, rel: &str, reason: &str) {
    lock.problems
        .push((rel.to_string(), format!("{rel}: {reason}")));
}

/// How many names a save tries for its new file. A name that a stopped save left is skipped.
const NAMES: u32 = 100;

/// Writes `bytes` as the file `chips.lock/<id>.txt` of `folder`, and makes the folder `chips.lock`
/// when there is none. The bytes go to a new file that starts with a dot, and then that file takes
/// the place of the old one. So the file has the old bytes or the new ones, and never a half. When
/// the write fails, the new file and a folder that this save made are removed. No other file is
/// touched.
pub(crate) fn write(folder: &Path, id: &str, bytes: &[u8]) -> io::Result<()> {
    let lock = folder.join("chips.lock");
    let mut made = false;
    let result = write_in(&lock, id, bytes, &mut made);
    // Only an empty folder goes, so a file of another save is never removed with it.
    if result.is_err() && made {
        let _ = fs::remove_dir(&lock);
    }
    result
}

/// The writing of [`write`] in the folder `lock`. `made` is set when this call makes the folder.
fn write_in(lock: &Path, id: &str, bytes: &[u8], made: &mut bool) -> io::Result<()> {
    let (mut file, temp) = open_new(lock, id, made)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = written.and_then(|()| fs::rename(&temp, lock.join(format!("{id}.txt"))));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// Makes a new file in `lock` for the save of `id`, and returns it with its path. A file that
/// already has the name is never touched, so the next name is tried.
fn open_new(lock: &Path, id: &str, made: &mut bool) -> io::Result<(fs::File, PathBuf)> {
    make_folder(lock, made)?;
    let pid = std::process::id();
    for n in 0..NAMES {
        let temp = lock.join(format!(".{id}.txt.{pid}.{n}.tmp"));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
        {
            Ok(file) => return Ok((file, temp)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            // The folder can go between the two calls of another save, so it is made again.
            Err(e) if e.kind() == io::ErrorKind::NotFound => make_folder(lock, made)?,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("no free name for the new file"))
}

/// Makes the folder `lock` when it is not there, and sets `made` when this call makes it.
fn make_folder(lock: &Path, made: &mut bool) -> io::Result<()> {
    match fs::create_dir(lock) {
        Ok(()) => {
            *made = true;
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder for one test, below the target folder of this build. It is removed at the end.
    fn test_folder(name: &str) -> std::path::PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/lock-tests");
        folder.join(name)
    }

    #[test]
    fn a_file_that_a_stopped_save_left_does_not_stop_the_next_save() {
        let folder = test_folder("stopped");
        let lock = folder.join("chips.lock");
        fs::create_dir_all(&lock).unwrap();
        let stale = lock.join(format!(".RQ-a.txt.{}.0.tmp", std::process::id()));
        fs::write(&stale, b"half").unwrap();
        write(&folder, "RQ-a", b"whole").unwrap();
        assert_eq!(fs::read(lock.join("RQ-a.txt")).unwrap(), b"whole");
        assert_eq!(fs::read(&stale).unwrap(), b"half");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_save_that_fails_leaves_no_folder_that_it_made() {
        let folder = test_folder("failed");
        fs::create_dir_all(&folder).unwrap();
        // A name of 240 bytes is a name of the target, but the new file has a longer name.
        let id = "a".repeat(240);
        assert!(write(&folder, &id, b"x").is_err());
        assert!(!folder.join("chips.lock").exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_folder_that_cannot_be_read_is_a_problem_of_the_lock() {
        let lock = read_lock(Path::new("no-such-folder-for-the-test"), &HashSet::new());
        assert!(lock.problems[0].1.starts_with("chips.lock: "));
    }
}
