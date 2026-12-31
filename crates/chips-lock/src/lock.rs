//! Reads the lock of a folder before `chips save` writes, and writes one receipt into it.

use chips_core::{
    RECEIPT_MAX, Refusal, check_document, file_bytes, is_id, read_receipt, refusal_message,
};
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// What `chips save` finds in the lock.
pub(crate) struct Lock {
    /// Each wrong file, with the path that it starts with, and its line for standard error. The
    /// list is sorted by the bytes of the paths.
    pub(crate) problems: Vec<(String, String)>,
    /// The bytes of the receipt that the lock holds for the requirement of the new receipt, when
    /// that receipt is good.
    pub(crate) held: Option<Vec<u8>>,
}

/// Reads the whole lock of `folder`. `ids` holds the ids of the list, and `target` is the id of the
/// new receipt, or empty when there is none. A folder with no lock has no problem.
pub(crate) fn inspect(folder: &Path, ids: &HashSet<&str>, target: &str) -> Lock {
    let mut lock = Lock {
        problems: Vec::new(),
        held: None,
    };
    let entries: Vec<OsString> = fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.file_name())
                .collect()
        })
        .unwrap_or_default();
    // A name that is `Chips.lock` is wrong, because some computers treat it as `chips.lock`.
    for name in &entries {
        if let Some(text) = name.to_str()
            && text != "chips.lock"
            && text.eq_ignore_ascii_case("chips.lock")
        {
            let line = format!("{text}: the name must be chips.lock, in small letters");
            lock.problems.push((text.to_string(), line));
        }
    }
    // Only the name exactly as it is decides whether there is a lock.
    if !entries.iter().any(|name| name == "chips.lock") {
        return lock;
    }
    let path = folder.join("chips.lock");
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_symlink() => {
            let line = "chips.lock: is a link, and chips does not follow a link";
            lock.problems.push(("chips.lock".into(), line.into()));
            return lock;
        }
        Ok(meta) if !meta.is_dir() => {
            lock.problems
                .push(("chips.lock".into(), "chips.lock: is not a folder".into()));
            return lock;
        }
        Ok(_) => {}
        Err(e) => {
            let line = format!("chips.lock: cannot read: {e}");
            lock.problems.push(("chips.lock".into(), line));
            return lock;
        }
    }
    let listing = match fs::read_dir(&path) {
        Ok(listing) => listing,
        Err(e) => {
            let line = format!("chips.lock: cannot read the folder: {e}");
            lock.problems.push(("chips.lock".into(), line));
            return lock;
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
        check_entry(&mut lock, &rel, name, file, &names, ids, target);
    }
    lock.problems.sort_by(|a, b| a.0.cmp(&b.0));
    lock
}

/// Checks one file of the lock. `rel` is its path, `name` its name, and `names` the names of all
/// files of the lock. A good receipt of `target` is kept in `lock.held`.
fn check_entry(
    lock: &mut Lock,
    rel: &str,
    name: &str,
    file: &Path,
    names: &HashSet<&str>,
    ids: &HashSet<&str>,
    target: &str,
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
    // A signature is not opened. It needs its receipt next to it, and nothing else.
    if !is_receipt {
        if !names.contains(format!("{id}.txt").as_str()) {
            return refuse(lock, rel, &format!("its receipt {id}.txt is not there"));
        }
        return;
    }
    let bytes = match file_bytes(file, RECEIPT_MAX) {
        Ok(bytes) => bytes,
        Err(e) => return refuse(lock, rel, &format!("cannot read the file: {e}")),
    };
    let checked = check_document(&bytes, RECEIPT_MAX).and_then(|()| {
        if read_receipt(&bytes)?.id == id.as_bytes() {
            Ok(())
        } else {
            Err(Refusal::Document("the receipt is for another requirement"))
        }
    });
    match checked {
        Err(refusal) => lock
            .problems
            .push((rel.to_string(), refusal_message(rel, &refusal))),
        Ok(()) if id == target => lock.held = Some(bytes),
        Ok(()) => {}
    }
}

/// Records a wrong file. The line starts with its path, a colon and a space.
fn refuse(lock: &mut Lock, rel: &str, reason: &str) {
    lock.problems
        .push((rel.to_string(), format!("{rel}: {reason}")));
}

/// Writes `bytes` as the file `chips.lock/<id>.txt` of `folder`, and makes the folder `chips.lock`
/// when there is none. The bytes go to a new file that starts with a dot, and then that file takes
/// the place of the old one. So the file has the old bytes or the new ones, and never a half. When
/// the write fails, the new file that this save made is removed. No other file is touched.
pub(crate) fn write(folder: &Path, id: &str, bytes: &[u8]) -> io::Result<()> {
    let lock = folder.join("chips.lock");
    if let Err(e) = fs::create_dir(&lock)
        && e.kind() != io::ErrorKind::AlreadyExists
    {
        return Err(e);
    }
    let target = lock.join(format!("{id}.txt"));
    let temp = lock.join(format!(".{id}.txt.{}.tmp", std::process::id()));
    // A file that exists already is not ours to remove, so the new file is opened with `create_new`.
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = written.and_then(|()| fs::rename(&temp, &target));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}
