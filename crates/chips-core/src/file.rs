//! Opens a file for the commands that read a document or a build.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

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

/// The bytes of the regular file at `path`. One byte more than `max` is read, so that a larger file
/// is seen as larger.
pub fn file_bytes(path: &Path, max: usize) -> io::Result<Vec<u8>> {
    let mut text = Vec::new();
    open_regular(path)?
        .take(max as u64 + 1)
        .read_to_end(&mut text)?;
    Ok(text)
}
