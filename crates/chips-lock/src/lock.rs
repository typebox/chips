//! Reads a folder that holds one file for each requirement: the lock `chips.lock` of the receipts,
//! the folder `chips.waivers` of the waivers, the folder `chips.debts` of the debts, the folder
//! `chips.approvals` of the approvals, and the folder `chips.byhand` of the files by hand.
//! `chips save` reads the lock and writes one receipt into it. The gates and `chips shown` only
//! read.

use chips_core::{
    RECEIPT_MAX, Refusal, check_document, file_bytes, is_id, read_receipt, refusal_message,
};
use std::collections::{BTreeMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// One kind of folder: its name, and how each of its files is read.
pub struct Kind<T> {
    /// The name of the folder in `<folder>`, such as `chips.lock`.
    pub name: &'static str,
    /// The word for one file in a message, such as `receipt`, `waiver` or `debt`.
    pub noun: &'static str,
    /// The words that a message uses for the folder, after `a name in`, such as `the lock`.
    pub words: &'static str,
    /// The largest file, in bytes. A larger file is refused.
    pub max: usize,
    /// Whether each document has a signature next to it, as `<id>.txt.sig`. A folder with no
    /// signatures refuses each such file.
    pub signed: bool,
    /// Reads the bytes of one file, which must be the document of the requirement `id`. It gives
    /// the values of the document, or the reason that chips refuses it.
    pub read: fn(&[u8], &str) -> Result<T, Refusal>,
}

/// The values of a receipt of the lock. The gate compares only the two fingerprints. `chips chain`
/// also shows the verdict, the tool and its version.
pub struct ReceiptValues {
    /// The SHA-256 of the requirement, as 64 lowercase hex digits.
    pub requirement_sha256: String,
    /// The SHA-256 of the build, as 64 lowercase hex digits.
    pub build_sha256: String,
    /// The verdict of the receipt. It is `pass`, because a receipt has no other.
    pub verdict: String,
    /// The name of the tool of the receipt.
    pub tool: String,
    /// The version of the tool of the receipt.
    pub tool_version: String,
}

/// The kind of the lock: one receipt for each requirement.
pub const LOCK: Kind<ReceiptValues> = Kind {
    name: "chips.lock",
    noun: "receipt",
    words: "the lock",
    max: RECEIPT_MAX,
    signed: true,
    read: read_receipt_values,
};

/// What a folder holds, as the commands read it: the wrong files, the documents that chips reads
/// with no problem, and the paths of the signatures next to them.
pub struct Folder<T> {
    /// The name of the folder, which starts each path in a message.
    pub name: &'static str,
    /// Each wrong file, with the path that it starts with, and its line for standard error. The
    /// list is sorted by the bytes of the path, and then by the bytes of the line, so two lines with
    /// one path come in one order.
    pub problems: Vec<(String, String)>,
    /// Each document that chips reads with no problem, by the id of its requirement.
    pub docs: BTreeMap<String, Stored<T>>,
    /// The path of each signature that is a regular file with its document next to it, by the id
    /// of the document. `read_folder` does not open these: [`read_signed`] does, and
    /// [`read_signatures`] calls it and keeps only the signatures. A kind with no signatures has
    /// none.
    pub signatures: BTreeMap<String, PathBuf>,
    /// Whether `<folder>` has a name of this kind, in any capitals or as a link or a file, or when
    /// chips cannot list `<folder>` to tell. Then there is a problem or a folder of this kind, and a
    /// question reads it. When this is false, the folder is not there, and the question has no
    /// line to give.
    pub present: bool,
}

/// A document of a folder, with its bytes and its values.
pub struct Stored<T> {
    /// The bytes of the file, as they are.
    pub bytes: Vec<u8>,
    /// The values that the reader of the kind gives for the bytes.
    pub values: T,
}

/// Reads the whole lock of `folder`. `ids` holds the ids of the list. A folder with no lock has no
/// problem. The receipts are read, and the signatures are only named.
pub fn read_lock(folder: &Path, ids: &HashSet<&str>) -> Folder<ReceiptValues> {
    read_folder(folder, &LOCK, ids)
}

/// Reads the folder of `kind` in `folder`. The rules are the same for each kind: a name is
/// `<id>.txt`, and a kind with signatures also takes `<id>.txt.sig`, which needs its document next
/// to it. `ids` holds the ids of the list.
pub fn read_folder<T>(folder: &Path, kind: &Kind<T>, ids: &HashSet<&str>) -> Folder<T> {
    let mut read = Folder {
        name: kind.name,
        problems: Vec::new(),
        docs: BTreeMap::new(),
        signatures: BTreeMap::new(),
        present: false,
    };
    fill(folder, kind, ids, &mut read);
    // Every way that `fill` ends comes here, so the problems are in one order for each one.
    read.problems.sort();
    read
}

/// Reads the folder of `kind` in `folder` into `dir`. Each `return` of this function is one way for
/// the read to end, and [`read_folder`] sorts the problems after each one.
fn fill<T>(folder: &Path, kind: &Kind<T>, ids: &HashSet<&str>, dir: &mut Folder<T>) {
    let name = kind.name;
    // When the folder cannot be read, chips does not know whether there is a folder of this name.
    let listed = fs::read_dir(folder).and_then(|listing| {
        listing
            .map(|entry| entry.map(|entry| entry.file_name()))
            .collect::<io::Result<Vec<OsString>>>()
    });
    let entries: Vec<OsString> = match listed {
        Ok(entries) => {
            dir.present = entries.iter().any(|entry| {
                entry
                    .to_str()
                    .is_some_and(|text| text.eq_ignore_ascii_case(name))
            });
            entries
        }
        Err(e) => {
            // A folder that cannot be listed may be a folder of this kind, so it counts as present.
            dir.present = true;
            let line = format!("{name}: cannot read the folder {}: {e}", folder.display());
            dir.problems.push((name.into(), line));
            return;
        }
    };
    // A name that is `Chips.lock` is wrong, because some computers treat it as `chips.lock`.
    for entry in &entries {
        if let Some(text) = entry.to_str()
            && text != name
            && text.eq_ignore_ascii_case(name)
        {
            let line = format!("{text}: the name must be {name}, in small letters");
            dir.problems.push((text.to_string(), line));
        }
    }
    // Only the name exactly as it is decides whether there is a folder.
    if !entries.iter().any(|entry| entry == name) {
        return;
    }
    let path = folder.join(name);
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_symlink() => {
            let line = format!("{name}: is a link, and chips does not follow a link");
            dir.problems.push((name.into(), line));
            return;
        }
        Ok(meta) if !meta.is_dir() => {
            dir.problems
                .push((name.into(), format!("{name}: is not a folder")));
            return;
        }
        Ok(_) => {}
        Err(e) => {
            let line = format!("{name}: cannot read: {e}");
            dir.problems.push((name.into(), line));
            return;
        }
    }
    let listing = match fs::read_dir(&path) {
        Ok(listing) => listing,
        Err(e) => {
            let line = format!("{name}: cannot read the folder: {e}");
            dir.problems.push((name.into(), line));
            return;
        }
    };
    let mut items = Vec::new();
    for entry in listing {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                let line = format!("{name}: cannot read a name: {e}");
                dir.problems.push((name.into(), line));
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
                let line = format!("{name}: a name in {} is not UTF-8", kind.words);
                dir.problems.push((name.into(), line));
            }
            Some(file) if file.chars().any(char::is_control) => {
                let line = format!("{name}: a name in {} has a control character", kind.words);
                dir.problems.push((name.into(), line));
            }
            Some(file) => items.push((file.to_string(), entry.path())),
        }
    }
    let names: HashSet<&str> = items.iter().map(|(file, _)| file.as_str()).collect();
    for (file, disk) in &items {
        let rel = format!("{name}/{file}");
        check_entry(dir, kind, &rel, file, disk, &names, ids);
    }
}

/// Checks one file of a folder. `rel` is its path, `file` its name, and `names` the names of all
/// files of the folder. A good document is kept in `dir.docs`, and a signature is named in
/// `dir.signatures`.
fn check_entry<T>(
    dir: &mut Folder<T>,
    kind: &Kind<T>,
    rel: &str,
    file: &str,
    disk: &Path,
    names: &HashSet<&str>,
    ids: &HashSet<&str>,
) {
    let (id, is_doc) = if let Some(id) = file.strip_suffix(".txt.sig") {
        if !kind.signed {
            let reason = format!("a {} needs no signature, so delete this file", kind.noun);
            return refuse(dir, rel, &reason);
        }
        (id, false)
    } else if let Some(id) = file.strip_suffix(".txt") {
        (id, true)
    } else {
        let form = if kind.signed {
            "<id>.txt or <id>.txt.sig"
        } else {
            "<id>.txt"
        };
        return refuse(dir, rel, &format!("the name is not {form}"));
    };
    if !is_id(id.as_bytes()) {
        return refuse(dir, rel, "the name has no requirement id");
    }
    if !ids.contains(id) {
        return refuse(dir, rel, "no requirement of the list has this id");
    }
    let meta = match fs::symlink_metadata(disk) {
        Ok(meta) => meta,
        Err(e) => return refuse(dir, rel, &format!("cannot read: {e}")),
    };
    if meta.is_symlink() {
        return refuse(dir, rel, "is a link, and chips does not follow a link");
    }
    if !meta.is_file() {
        return refuse(dir, rel, "is not a regular file");
    }
    // A signature is not opened here. It needs its document next to it, and nothing else.
    if !is_doc {
        if !names.contains(format!("{id}.txt").as_str()) {
            let reason = format!("its {} {id}.txt is not there", kind.noun);
            return refuse(dir, rel, &reason);
        }
        dir.signatures.insert(id.to_string(), disk.to_path_buf());
        return;
    }
    let bytes = match file_bytes(disk, kind.max) {
        Ok(bytes) => bytes,
        Err(e) => return refuse(dir, rel, &format!("cannot read the file: {e}")),
    };
    match (kind.read)(&bytes, id) {
        Err(refusal) => dir
            .problems
            .push((rel.to_string(), refusal_message(rel, &refusal))),
        Ok(values) => {
            dir.docs.insert(id.to_string(), Stored { bytes, values });
        }
    }
}

/// The values of a receipt, read from its bytes. The receipt must be for the requirement `id`.
fn read_receipt_values(text: &[u8], id: &str) -> Result<ReceiptValues, Refusal> {
    check_document(text, RECEIPT_MAX).and_then(|()| {
        let item = read_receipt(text)?;
        if item.id != id.as_bytes() {
            return Err(Refusal::Document("the receipt is for another requirement"));
        }
        Ok(ReceiptValues {
            requirement_sha256: String::from_utf8_lossy(item.requirement_sha256).into_owned(),
            build_sha256: String::from_utf8_lossy(item.build_sha256).into_owned(),
            verdict: String::from_utf8_lossy(item.verdict).into_owned(),
            tool: String::from_utf8_lossy(item.tool).into_owned(),
            tool_version: String::from_utf8_lossy(item.tool_version).into_owned(),
        })
    })
}

/// Records a wrong file. The line starts with its path, a colon and a space.
fn refuse<T>(dir: &mut Folder<T>, rel: &str, reason: &str) {
    dir.problems
        .push((rel.to_string(), format!("{rel}: {reason}")));
}

/// Reads each signature that the folder names, and parses it. A signature that chips does not read
/// becomes a problem of the folder, and the problems stay in the order of the path and then of the
/// line. The result holds each good signature by the id of its document, with its bytes.
pub fn read_signed<T>(dir: &mut Folder<T>) -> BTreeMap<String, Stored<chips_core::Signature>> {
    let mut signatures = BTreeMap::new();
    for (id, path) in &dir.signatures {
        let rel = format!("{}/{id}.txt.sig", dir.name);
        match read_signature(path) {
            Ok(signature) => {
                signatures.insert(id.clone(), signature);
            }
            Err(reason) => dir.problems.push((rel.clone(), format!("{rel}: {reason}"))),
        }
    }
    dir.problems.sort();
    signatures
}

/// The same as [`read_signed`], without the bytes: each good signature by the id of its document.
pub fn read_signatures<T>(dir: &mut Folder<T>) -> BTreeMap<String, chips_core::Signature> {
    read_signed(dir)
        .into_iter()
        .map(|(id, signature)| (id, signature.values))
        .collect()
}

/// Reads the signature at `path` and parses it. The error is the reason for standard error.
fn read_signature(path: &Path) -> Result<Stored<chips_core::Signature>, String> {
    let bytes = chips_core::read_limited(path).map_err(|e| format!("cannot read the file: {e}"))?;
    let values = chips_core::parse_signature(&bytes)
        .ok_or_else(|| "not an SSH signature of the form chips reads".to_string())?;
    Ok(Stored { bytes, values })
}

/// How many names a save tries for its new file. A name that a stopped save left is skipped.
const NAMES: u32 = 100;

/// Writes `bytes` as the file `chips.lock/<id>.txt` of `folder`, and makes the folder `chips.lock`
/// when there is none. The bytes go to a new file that starts with a dot, and then that file takes
/// the place of the old one. So the file has the old bytes or the new ones, and never a half. When
/// the write fails, the new file and a folder that this save made are removed. No other file is
/// touched.
pub(crate) fn write(folder: &Path, id: &str, bytes: &[u8]) -> io::Result<()> {
    let lock = folder.join(LOCK.name);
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
