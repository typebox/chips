//! The paths of a coverage report and of a trace. A path has `/` between its parts on each computer.
//! chips finds the file of a path from its words, and it never follows a link.

use chips_core::{entry_named, open_regular, sha256_hex};
use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

/// The most forms of the folder that chips tries. A folder with more links than this is refused.
const MAX_FORMS: usize = 64;

/// Why a path of the folder is not a regular file on the disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// No entry has this name.
    NotThere,
    /// One part of the path is a link, and chips does not follow a link.
    Link,
    /// The last part is not a file, or a part before it is not a folder.
    NotRegular,
    /// The name on the disk has other capitals than the path.
    OtherCapitals,
}

impl Missing {
    /// The words of the reason, after the path of the file.
    pub fn words(self) -> &'static str {
        match self {
            Missing::NotThere => "it is not there",
            Missing::Link => "it is a link, and chips does not follow a link",
            Missing::NotRegular => "it is not a regular file",
            Missing::OtherCapitals => "a name on the disk has other capitals",
        }
    }
}

/// Each `\` read as `/`, because a tool on Windows writes the one and a tool elsewhere the other.
pub fn slashes(path: &str) -> String {
    path.replace('\\', "/")
}

/// Whether a path is a full path: it starts with `/`, or with one letter and `:`.
pub fn is_full(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.first() == Some(&b'/')
        || (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
}

/// Whether a path, with `/` between its parts, is the form of a path in the folder. No part is
/// empty, and no part ends with a dot or a space, so `..` is refused too. The whole path does not
/// start with one letter and `:`, and it has no `\` and no control character.
pub fn clear_form(rel: &str) -> bool {
    let bytes = rel.as_bytes();
    if bytes.is_empty()
        || rel.contains('\\')
        || rel.chars().any(char::is_control)
        || (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
    {
        return false;
    }
    rel.split('/')
        .all(|part| !part.is_empty() && !part.ends_with(['.', ' ']))
}

/// The folder's full path with its drive letter lowered, so that `C:` and `c:` compare the same. The
/// rest of the path is kept as it is.
fn drive_lower(text: &str) -> String {
    let bytes = text.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        format!("{}{}", bytes[0].to_ascii_lowercase() as char, &text[1..])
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

/// The folder as the system gives it, and each form that it takes after one of its links is
/// followed. Each form is a full path with `/` between its parts, and none ends with `/`.
///
/// A tool can write the path of a file after a link, so chips accepts each of these forms. The
/// list is empty when the system gives no path for the folder.
pub fn folder_forms(folder: &Path) -> Vec<String> {
    let Ok(start) = std::path::absolute(folder) else {
        return Vec::new();
    };
    let mut queue = vec![lexical(&start)];
    let mut index = 0;
    while index < queue.len() && queue.len() < MAX_FORMS {
        let form = queue[index].clone();
        index += 1;
        let parts: Vec<Component> = form.components().collect();
        let mut prefix = PathBuf::new();
        for (at, part) in parts.iter().enumerate() {
            prefix.push(part);
            if !is_link(&prefix) {
                continue;
            }
            let Ok(target) = fs::read_link(&prefix) else {
                continue;
            };
            let base = prefix.parent().map(Path::to_path_buf).unwrap_or_default();
            let mut next = if target.is_absolute() {
                target
            } else {
                base.join(target)
            };
            for rest in &parts[at + 1..] {
                next.push(rest);
            }
            let next = lexical(&next);
            if !queue.contains(&next) {
                queue.push(next);
            }
        }
    }
    queue.iter().map(|form| text_of(form)).collect()
}

/// The path without its `.` and `..` parts, as far as the words of the path show them.
fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir
                if matches!(out.components().next_back(), Some(Component::Normal(_))) =>
            {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// The text of a path with `/` between its parts. The verbatim prefix that Windows gives a full
/// path, such as `\\?\C:`, and `\\?\UNC\host`, is taken off, so the text is the form that a tool
/// writes.
fn text_of(path: &Path) -> String {
    let slashed = slashes(&path.to_string_lossy());
    let plain = match slashed.strip_prefix("//?/UNC/") {
        Some(rest) => format!("//{rest}"),
        None => slashed.strip_prefix("//?/").unwrap_or(&slashed).to_string(),
    };
    plain.trim_end_matches('/').to_string()
}

/// Whether the path is a link, without following it.
fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
}

/// The file at `rel` below `folder`, found part by part. Each part has exactly the name of the disk,
/// with the same capitals, and no part is a link. The last part is a regular file, which is not
/// opened here.
///
/// # Errors
///
/// The reason that the file is not there, as a [`Missing`].
pub fn locate(folder: &Path, rel: &str) -> Result<PathBuf, Missing> {
    let parts: Vec<&str> = rel.split('/').collect();
    let mut at = folder.to_path_buf();
    for (index, part) in parts.iter().enumerate() {
        let last = index + 1 == parts.len();
        let next = match entry_named(&at, part) {
            Ok(Some(path)) => path,
            Ok(None) if fs::symlink_metadata(at.join(part)).is_ok() => {
                return Err(Missing::OtherCapitals);
            }
            Ok(None) | Err(_) => return Err(Missing::NotThere),
        };
        let meta = fs::symlink_metadata(&next).map_err(|_| Missing::NotThere)?;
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
        newlines: 0,
        last: None,
    };
    let sha256 = sha256_hex(&mut counter)?;
    let lines = counter.newlines + u64::from(counter.last.is_some_and(|byte| byte != b'\n'));
    Ok((sha256, lines))
}

/// A reader that counts the `\n` of what it gives, and keeps the last byte.
struct Counter<R> {
    inner: R,
    newlines: u64,
    last: Option<u8>,
}

impl<R: Read> Read for Counter<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        let bytes = &buf[..n];
        self.newlines += bytes.iter().filter(|byte| **byte == b'\n').count() as u64;
        if let Some(last) = bytes.last() {
            self.last = Some(*last);
        }
        Ok(n)
    }
}
