//! The folder of the traces of day 21, read as a whole. `chips graph`, `chips touched` and `chips
//! audit` all read it, so the rules are here once. Each name in it is `<id>.txt`, and it is a trace
//! for that id. A name that breaks this is one line for standard error, and the reader gives no
//! answer.

use crate::{ReadTrace, read_trace_file};
use chips_core::is_id;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::Path;

/// Reads the folder `traces`, and gives each trace by the id of its requirement. A name that starts
/// with a dot is not looked at. The lines are in the order of the bytes of the names, and a name
/// that is not UTF-8 or has a control character gets one line together, which comes first.
///
/// # Errors
///
/// The lines for standard error, when a name is wrong or the folder cannot be listed.
pub fn read_folder(traces: &Path) -> Result<HashMap<String, ReadTrace>, Vec<String>> {
    let found = read_names(traces, check)?;
    Ok(found
        .into_iter()
        .map(|(_, (id, trace))| (id, trace))
        .collect())
}

/// Reads each name of the folder `dir` that does not start with a dot, and gives what `check` makes
/// of it, in the order of the bytes of the names. `check` gets the path of the entry, the name as
/// the command line has it, with the folder first, and the text of the name. A name that is not
/// UTF-8 or has a control character is not given to `check`; it gets one line together, which comes
/// first.
///
/// # Errors
///
/// The lines for standard error: the folder cannot be listed, or a name is refused by `check`.
pub fn read_names<T>(
    dir: &Path,
    mut check: impl FnMut(&Path, &str, &str) -> Result<T, Vec<String>>,
) -> Result<Vec<(String, T)>, Vec<String>> {
    let shown = dir.to_string_lossy().into_owned();
    let names = match list_names(dir) {
        Ok(names) => names,
        Err(e) => return Err(vec![format!("{shown}: cannot read the folder: {e}")]),
    };
    let mut lines = Vec::new();
    let mut found = Vec::new();
    let mut unclear = false;
    for name in &names {
        let Some(text) = name
            .to_str()
            .filter(|text| !text.chars().any(char::is_control))
        else {
            unclear = true;
            continue;
        };
        let shown_name = format!("{shown}/{text}");
        match check(&dir.join(name), &shown_name, text) {
            Ok(value) => found.push((text.to_string(), value)),
            Err(mut refused) => lines.append(&mut refused),
        }
    }
    if unclear {
        lines.insert(
            0,
            format!("{shown}: a name in this folder is not UTF-8 or has a control character"),
        );
    }
    if lines.is_empty() {
        Ok(found)
    } else {
        Err(lines)
    }
}

/// The names in `dir` that do not start with a dot, in the order of their bytes.
fn list_names(dir: &Path) -> io::Result<Vec<OsString>> {
    let mut names: Vec<OsString> = fs::read_dir(dir)?
        .map(|entry| entry.map(|found| found.file_name()))
        .collect::<io::Result<_>>()?;
    names.retain(|name| name.as_encoded_bytes().first() != Some(&b'.'));
    names.sort_by(|a, b| a.as_encoded_bytes().cmp(b.as_encoded_bytes()));
    Ok(names)
}

/// Checks one name of the folder of traces, whose text is `name` and whose path is `path`. `shown`
/// is the name as the command line has it, with the folder first. It gives the id and the trace, or
/// the line that refuses the name.
fn check(path: &Path, shown: &str, name: &str) -> Result<(String, ReadTrace), Vec<String>> {
    let id = name
        .strip_suffix(".txt")
        .filter(|id| is_id(id.as_bytes()))
        .ok_or_else(|| vec![format!("{shown}: the name is not <id>.txt")])?;
    // A link is refused before the file is read, because read_trace_file would follow the link.
    // Folders and pipes are refused by read_trace_file itself, before it opens them.
    let meta =
        fs::symlink_metadata(path).map_err(|e| vec![format!("{shown}: cannot read it: {e}")])?;
    if meta.file_type().is_symlink() {
        return Err(vec![format!(
            "{shown}: it is a link, and chips does not follow a link"
        )]);
    }
    let trace = read_trace_file(path, shown).map_err(|line| vec![line])?;
    if trace.requirement != id {
        return Err(vec![format!(
            "{shown}:2: the trace is for another requirement"
        )]);
    }
    Ok((id.to_string(), trace))
}
