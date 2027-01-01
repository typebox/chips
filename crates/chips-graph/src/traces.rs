//! The folder of the traces that `chips graph` reads. Each name in it is `<id>.txt`, and it is a
//! trace for that id. A name that breaks this is one line for standard error, and chips answers
//! nothing.

use chips_core::is_id;
use chips_trace::{ReadTrace, read_trace_file};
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
pub fn read(traces: &Path) -> Result<HashMap<String, ReadTrace>, Vec<String>> {
    let shown = traces.to_string_lossy().into_owned();
    let names = match list(traces) {
        Ok(names) => names,
        Err(e) => return Err(vec![format!("{shown}: cannot read the folder: {e}")]),
    };
    let mut lines = Vec::new();
    let mut found = HashMap::new();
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
        match check(&traces.join(name), &shown_name, text) {
            Ok((id, trace)) => {
                found.insert(id, trace);
            }
            Err(line) => lines.push(line),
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

/// The names in `traces` that do not start with a dot, in the order of their bytes.
fn list(traces: &Path) -> io::Result<Vec<OsString>> {
    let mut names: Vec<OsString> = fs::read_dir(traces)?
        .map(|entry| entry.map(|found| found.file_name()))
        .collect::<io::Result<_>>()?;
    names.retain(|name| name.as_encoded_bytes().first() != Some(&b'.'));
    names.sort_by(|a, b| a.as_encoded_bytes().cmp(b.as_encoded_bytes()));
    Ok(names)
}

/// Checks one name of the folder, whose text is `name` and whose path is `path`. `shown` is the
/// name as the command line has it, with the folder first. It gives the id and the trace, or the
/// line that refuses the name.
fn check(path: &Path, shown: &str, name: &str) -> Result<(String, ReadTrace), String> {
    let id = name
        .strip_suffix(".txt")
        .filter(|id| is_id(id.as_bytes()))
        .ok_or_else(|| format!("{shown}: the name is not <id>.txt"))?;
    // The kind is read before the file is opened, because a pipe can wait for data for ever.
    let meta = fs::symlink_metadata(path).map_err(|e| format!("{shown}: cannot read it: {e}"))?;
    if meta.file_type().is_symlink() {
        return Err(format!(
            "{shown}: it is a link, and chips does not follow a link"
        ));
    }
    if meta.is_dir() {
        return Err(format!("{shown}: it is a folder"));
    }
    if !meta.is_file() {
        return Err(format!("{shown}: it is not a regular file"));
    }
    let trace = read_trace_file(path, shown)?;
    if trace.requirement != id {
        return Err(format!("{shown}:2: the trace is for another requirement"));
    }
    Ok((id.to_string(), trace))
}
