//! The paths of a coverage report and of a trace. A path has `/` between its parts on each computer.
//! chips finds the file of a path from its words, and it never follows a link.

use chips_core::{open_regular, sha256_hex};
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// Why a path of the folder is not a regular file on the disk.
#[derive(Debug)]
pub enum Missing {
    /// No entry has this name, or a part before it is not there.
    NotThere,
    /// One part of the path is a link, and chips does not follow a link.
    Link,
    /// The last part is not a file, or a part before it is not a folder.
    NotRegular,
    /// The name on the disk has other capitals than the path.
    OtherCapitals,
    /// The disk refused to say what is there, such as a folder without permission to list it.
    /// This is no answer, and it is not the same as a missing file.
    Unreadable(io::Error),
}

impl Missing {
    /// The words of the reason, after the path of the file.
    pub fn words(&self) -> &'static str {
        match self {
            Missing::NotThere => "it is not there",
            Missing::Link => "it is a link, and chips does not follow a link",
            Missing::NotRegular => "it is not a regular file",
            Missing::OtherCapitals => "a name on the disk has other capitals",
            Missing::Unreadable(_) => "the disk does not say what is there",
        }
    }
}

/// The reason of an error of the disk: only a file that is really not there is `NotThere`.
pub fn not_there(error: io::Error) -> Missing {
    if error.kind() == io::ErrorKind::NotFound {
        Missing::NotThere
    } else {
        Missing::Unreadable(error)
    }
}

/// Each `\` read as `/`, because a tool on Windows writes the one and a tool elsewhere the other.
pub fn slashes(path: &str) -> String {
    path.replace('\\', "/")
}

/// Whether the bytes start with one ASCII letter and `:`, which is the start of a drive.
fn has_drive(bytes: &[u8]) -> bool {
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// Whether a path is a full path: it starts with `/`, or with one letter and `:`.
pub fn is_full(path: &str) -> bool {
    path.as_bytes().first() == Some(&b'/') || has_drive(path.as_bytes())
}

/// Whether a path, with `/` between its parts, is the form of a path in the folder. No part is
/// empty, and no part ends with a dot or a space, so `..` is refused too. The whole path does not
/// start with one letter and `:`, and it has no `\` and no control character.
pub fn clear_form(rel: &str) -> bool {
    if rel.is_empty()
        || rel.contains('\\')
        || rel.chars().any(char::is_control)
        || has_drive(rel.as_bytes())
    {
        return false;
    }
    rel.split('/')
        .all(|part| !part.is_empty() && !part.ends_with(['.', ' ']))
}

/// The path with its drive letter lowered, so that `C:` and `c:` compare the same. The rest of the
/// path is kept as it is.
fn drive_lower(text: &str) -> String {
    if has_drive(text.as_bytes()) {
        format!(
            "{}{}",
            text.as_bytes()[0].to_ascii_lowercase() as char,
            &text[1..]
        )
    } else {
        text.to_string()
    }
}

/// The part of the full path `path` after one of the `forms` of the folder and a `/`, or `None`
/// when no form is a prefix of it. The drive letter can be small or large in either text.
pub fn full_rest(path: &str, forms: &[String]) -> Option<String> {
    let path = drive_lower(path);
    forms.iter().find_map(|form| {
        let form = drive_lower(form);
        let rest = path.strip_prefix(form.as_str())?.strip_prefix('/')?;
        Some(rest.to_string())
    })
}

/// The two forms of the path of the folder: as the system gives it, and after its links, which is
/// the path that `fs::canonicalize` gives. A form that is not UTF-8 is left out, because two names
/// that are not UTF-8 can look the same once they are made into text.
pub fn folder_forms(folder: &Path) -> Vec<String> {
    let mut forms: Vec<String> = Vec::new();
    let given = std::path::absolute(folder).ok();
    let after_links = fs::canonicalize(folder).ok();
    for path in [given, after_links].into_iter().flatten() {
        if let Some(form) = text_of(&path)
            && !forms.contains(&form)
        {
            forms.push(form);
        }
    }
    forms
}

/// The text of a path with `/` between its parts. The verbatim prefix that Windows gives, such as
/// `\\?\C:` or `\\?\UNC\host`, is taken off, so the text is the form that a tool writes. `None`
/// for a path that is not UTF-8.
fn text_of(path: &Path) -> Option<String> {
    let slashed = slashes(path.to_str()?);
    let plain = match slashed.strip_prefix("//?/UNC/") {
        Some(rest) => format!("//{rest}"),
        None => slashed.strip_prefix("//?/").unwrap_or(&slashed).to_string(),
    };
    Some(plain.trim_end_matches('/').to_string())
}

/// The names of the entries of each folder that is read. One command reads each folder once, so a
/// folder with many files is listed one time, not once for each file.
pub struct Disk {
    /// The folder of the command, where a path of a trace or a report begins.
    folder: PathBuf,
    /// The names in each folder that was read, or the kind and message of the error of reading it.
    listings: HashMap<PathBuf, Result<Vec<OsString>, (io::ErrorKind, String)>>,
}

impl Disk {
    /// A disk for the files below `folder`, with no folder read yet.
    pub fn new(folder: &Path) -> Disk {
        Disk {
            folder: folder.to_path_buf(),
            listings: HashMap::new(),
        }
    }

    /// The names in `dir`, read the first time that it is asked for.
    fn names(&mut self, dir: &Path) -> io::Result<&[OsString]> {
        let listing = self.listings.entry(dir.to_path_buf()).or_insert_with(|| {
            fs::read_dir(dir)
                .and_then(|entries| {
                    entries
                        .map(|entry| entry.map(|found| found.file_name()))
                        .collect()
                })
                .map_err(|e| (e.kind(), e.to_string()))
        });
        match listing {
            Ok(names) => Ok(names.as_slice()),
            Err((kind, text)) => Err(io::Error::new(*kind, text.clone())),
        }
    }

    /// The file at `rel` below the folder, found part by part. Each part has exactly the name of the
    /// disk, with the same capitals, and no part is a link. The last part is a regular file, which
    /// is not opened here.
    ///
    /// # Errors
    ///
    /// The reason that the file is not there, or that the disk does not say. A folder that cannot be
    /// listed is [`Missing::Unreadable`], and it is never taken for a folder with no file.
    pub fn locate(&mut self, rel: &str) -> Result<PathBuf, Missing> {
        let parts: Vec<&str> = rel.split('/').collect();
        let mut at = self.folder.clone();
        for (index, part) in parts.iter().enumerate() {
            let last = index + 1 == parts.len();
            let names = self.names(&at).map_err(not_there)?;
            if !names
                .iter()
                .any(|name| name.as_os_str() == OsStr::new(part))
            {
                // The listing is good and it does not have the name. Another error from the disk,
                // such as one for a name that Windows cannot hold, still means that it is not there.
                return Err(match fs::symlink_metadata(at.join(part)) {
                    Ok(_) => Missing::OtherCapitals,
                    Err(_) => Missing::NotThere,
                });
            }
            let next = at.join(part);
            let meta = fs::symlink_metadata(&next).map_err(not_there)?;
            if meta.file_type().is_symlink() {
                return Err(Missing::Link);
            }
            if (last && !meta.is_file()) || (!last && !meta.is_dir()) {
                return Err(Missing::NotRegular);
            }
            at = next;
        }
        Ok(at)
    }
}

/// Reads the file once, and gives its SHA-256 and its number of lines. A line is each `\n`, and
/// one more when there is text after the last `\n`.
///
/// Counting while the hash reads means that chips reads each file one time.
///
/// # Errors
///
/// The error of opening or reading the file.
pub fn read_counted(path: &Path) -> io::Result<(String, u64)> {
    let mut counter = Counter {
        inner: open_regular(path)?,
        line_ends: 0,
        last: None,
    };
    let sha256 = sha256_hex(&mut counter)?;
    let lines = counter.line_ends + u64::from(counter.last.is_some_and(|byte| byte != b'\n'));
    Ok((sha256, lines))
}

/// A reader that counts the `\n` of what it gives, and keeps the last byte.
struct Counter<R> {
    inner: R,
    line_ends: u64,
    last: Option<u8>,
}

impl<R: Read> Read for Counter<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        let bytes = &buf[..n];
        self.line_ends += bytes.iter().filter(|byte| **byte == b'\n').count() as u64;
        if let Some(last) = bytes.last() {
            self.last = Some(*last);
        }
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder for one test, below the target folder of this build. It is made empty first.
    fn test_folder(name: &str) -> PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/trace-paths-tests")
            .join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_relative_folder_has_the_form_that_canonicalize_gives() {
        // The tests run in the folder of this crate, where `src` is a real folder.
        let forms = folder_forms(Path::new("src"));
        let after = text_of(&fs::canonicalize("src").unwrap()).unwrap();
        assert!(forms.contains(&after), "{forms:?} does not have {after}");
        assert!(after.ends_with("/chips-trace/src"), "{after}");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_the_folder_gives_the_form_after_it() {
        // `house` is a link to `real`. The folder as given has the name of the link, and the form
        // after the links has the name of the real folder.
        let root = test_folder("link");
        let real = root.join("real");
        fs::create_dir_all(&real).unwrap();
        std::os::unix::fs::symlink(&real, root.join("house")).unwrap();
        let forms = folder_forms(&root.join("house"));
        let after = text_of(&fs::canonicalize(&real).unwrap()).unwrap();
        assert!(forms.contains(&after), "{forms:?} does not have {after}");
        assert_eq!(forms.len(), 2, "{forms:?}");
    }

    #[cfg(unix)]
    #[test]
    fn a_form_that_is_not_utf8_is_left_out() {
        use std::os::unix::ffi::OsStrExt;
        let path = Path::new(OsStr::from_bytes(b"/tmp/\xff"));
        assert_eq!(text_of(path), None);
    }

    #[test]
    fn a_folder_that_is_not_there_is_not_there_and_a_file_in_the_way_is_not_a_folder() {
        let root = test_folder("missing");
        let mut disk = Disk::new(&root.join("no-such-folder"));
        assert!(matches!(disk.locate("src/door.rs"), Err(Missing::NotThere)));
        fs::write(root.join("file"), b"text").unwrap();
        let mut disk = Disk::new(&root);
        assert!(matches!(
            disk.locate("file/door.rs"),
            Err(Missing::NotRegular)
        ));
    }

    #[test]
    fn a_name_the_listing_does_not_have_is_not_there_even_when_the_disk_refuses_the_name() {
        // Windows gives another error than NotFound for a name that it cannot hold, such as `a?b.rs`.
        // The listing is good and it has no such name, so the file is not there.
        let root = test_folder("not-listed-name");
        fs::create_dir_all(root.join("src")).unwrap();
        let mut disk = Disk::new(&root);
        assert!(matches!(disk.locate("src/a?b.rs"), Err(Missing::NotThere)));
    }

    #[test]
    fn a_refused_listing_is_no_answer_and_not_a_missing_file() {
        // The disk can refuse to list a folder, which is not the same as the folder being gone. The
        // error is kept, so that the command can say that it has no answer.
        let refused = io::Error::from(io::ErrorKind::PermissionDenied);
        assert!(matches!(not_there(refused), Missing::Unreadable(_)));
        let gone = io::Error::from(io::ErrorKind::NotFound);
        assert!(matches!(not_there(gone), Missing::NotThere));
    }

    #[test]
    fn each_folder_is_listed_once_for_one_disk() {
        let root = test_folder("listed-once");
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/a.rs"), b"a").unwrap();
        fs::write(root.join("src/b.rs"), b"b").unwrap();
        let mut disk = Disk::new(&root);
        assert!(disk.locate("src/a.rs").is_ok());
        assert!(disk.locate("src/b.rs").is_ok());
        assert_eq!(disk.listings.len(), 2, "the root and src, and no more");
    }
}
