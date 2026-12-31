//! Walks the folder `docs` of one folder. Each document has a place that says what it is. The
//! list has the requirements, and only when no file is wrong.

use chips_core::{
    MAX_LEN, Tree, entry_named, file_bytes, read_requirement, refusal_message, walk_tree,
};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// What a document is. The nearest folder above it with one of these names decides.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Requirement,
    Decision,
    Lens,
}

/// A file with a name that ends with `.md`, below `docs`.
struct Doc {
    /// The path in the list, such as `docs/epics/house/requirements/RQ-one-door.md`.
    rel: String,
    /// The path on disk.
    disk: PathBuf,
    /// The name of the file, such as `RQ-one-door.md`.
    name: String,
    kind: Kind,
}

/// Finds the requirements below the folder `docs` of `folder`. It returns the id and the path of
/// each requirement, in the order of the bytes of the ids.
///
/// When a file is wrong, or when there is no requirement, it returns the lines for standard error
/// instead, in the order of the bytes of the paths. Each wrong file has one line.
///
/// # Errors
///
/// The lines for standard error, when chips cannot give a list.
pub fn find(folder: &Path) -> Result<Vec<(String, String)>, Vec<String>> {
    let shown = folder.display();
    let docs = match entry_named(folder, "docs") {
        Ok(Some(path)) if path.is_dir() => path,
        Ok(_) => return Err(vec![format!("{shown}: there is no folder docs")]),
        Err(e) => return Err(vec![format!("{shown}: cannot read the folder: {e}")]),
    };
    let Tree { files, mut wrong } = walk_tree(&docs, "docs");
    let mut list = Vec::new();
    for file in files {
        if !file.name.ends_with(".md") {
            continue;
        }
        match kind_of(&file.rel) {
            Some(kind) => list.push(Doc {
                rel: file.rel,
                disk: file.disk,
                name: file.name,
                kind,
            }),
            None if file.name.starts_with("RQ-") || file.name.starts_with("DD-") => {
                let line = format!(
                    "{}: no folder requirements, decisions or lenses above it",
                    file.rel
                );
                wrong.push((file.rel, line));
            }
            None => {}
        }
    }

    // A lens needs a requirement or a decision with the same file name, wrong or not.
    let names: HashSet<&str> = list
        .iter()
        .filter(|d| d.kind != Kind::Lens)
        .map(|d| d.name.as_str())
        .collect();
    let mut ids: HashMap<&str, usize> = HashMap::new();
    for doc in list.iter().filter(|d| d.kind != Kind::Lens) {
        *ids.entry(stem(&doc.name)).or_default() += 1;
    }
    let mut rows = Vec::new();
    for doc in &list {
        let shared = doc.kind != Kind::Lens && ids.get(stem(&doc.name)).is_some_and(|n| *n > 1);
        match check(doc, &names) {
            Err(line) => wrong.push((doc.rel.clone(), line)),
            Ok(_) if shared => {
                wrong.push((
                    doc.rel.clone(),
                    format!("{}: another document has this id", doc.rel),
                ));
            }
            Ok(Some(id)) => rows.push((id, doc.rel.clone())),
            Ok(None) => {}
        }
    }
    if !wrong.is_empty() {
        wrong.sort_by(|a, b| a.0.cmp(&b.0));
        return Err(wrong.into_iter().map(|(_, line)| line).collect());
    }
    if rows.is_empty() {
        return Err(vec![format!("{shown}: there is no requirement below docs")]);
    }
    rows.sort();
    Ok(rows)
}

/// The kind that the nearest folder above a file gives it, among the folders below `docs`. `rel`
/// is the path of the file in the list.
fn kind_of(rel: &str) -> Option<Kind> {
    rel.split('/').rev().skip(1).find_map(folder_kind)
}

/// The kind that a folder with this name gives to the files below it.
fn folder_kind(name: &str) -> Option<Kind> {
    match name {
        "requirements" => Some(Kind::Requirement),
        "decisions" => Some(Kind::Decision),
        "lenses" => Some(Kind::Lens),
        _ => None,
    }
}

/// Checks one document. It returns its id when it is a requirement, and the line for standard
/// error when chips refuses it.
fn check(doc: &Doc, names: &HashSet<&str>) -> Result<Option<String>, String> {
    let rel = &doc.rel;
    match doc.kind {
        Kind::Lens if names.contains(doc.name.as_str()) => Ok(None),
        Kind::Lens => Err(format!(
            "{rel}: no requirement or decision has this file name"
        )),
        Kind::Decision if doc.name.starts_with("DD-") => Ok(None),
        Kind::Decision => Err(format!("{rel}: the name of a decision starts with DD-")),
        Kind::Requirement => {
            let text = file_bytes(&doc.disk, MAX_LEN)
                .map_err(|e| format!("{rel}: cannot read the file: {e}"))?;
            let req = read_requirement(&text).map_err(|refusal| refusal_message(rel, &refusal))?;
            // The id is ASCII, because the reader checks it.
            let id = String::from_utf8_lossy(req.id).into_owned();
            if doc.name != format!("{id}.md") {
                return Err(format!("{rel}: the name is not its id and .md"));
            }
            Ok(Some(id))
        }
    }
}

/// The name of a file without `.md`. It is the id of a document.
fn stem(name: &str) -> &str {
    name.strip_suffix(".md").unwrap_or(name)
}
