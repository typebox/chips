//! Walks the folder `docs` of one folder. Each document has a place that says what it is. The
//! list has the requirements, and only when no file is wrong.

use chips_core::{MAX_LEN, file_bytes, read_requirement, refusal_message};
use std::collections::{HashMap, HashSet};
use std::fs::{self, DirEntry};
use std::io;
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

/// What the walk has found: the documents, and each wrong file or folder with its line.
#[derive(Default)]
struct Walk {
    docs: Vec<Doc>,
    /// Each line for standard error, with the path of its file or folder first.
    wrong: Vec<(String, String)>,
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
    let entries =
        read_entries(folder).map_err(|e| vec![format!("{shown}: cannot read the folder: {e}")])?;
    let docs = entries
        .iter()
        .find(|e| e.file_name().as_os_str() == "docs")
        .map(DirEntry::path)
        .filter(|p| p.is_dir())
        .ok_or_else(|| vec![format!("{shown}: there is no folder docs")])?;
    let mut walk = Walk::default();
    visit(&docs, "docs", None, &mut walk);
    let Walk { docs, mut wrong } = walk;

    // A lens needs a requirement or a decision with the same file name, wrong or not.
    let names: HashSet<&str> = docs
        .iter()
        .filter(|d| d.kind != Kind::Lens)
        .map(|d| d.name.as_str())
        .collect();
    let mut ids: HashMap<&str, usize> = HashMap::new();
    for doc in docs.iter().filter(|d| d.kind != Kind::Lens) {
        *ids.entry(stem(&doc.name)).or_default() += 1;
    }
    let mut rows = Vec::new();
    for doc in &docs {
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

/// The entries of `dir`. One entry that cannot be read is an error for the whole folder.
fn read_entries(dir: &Path) -> io::Result<Vec<DirEntry>> {
    fs::read_dir(dir).and_then(|entries| entries.collect())
}

/// Looks at each entry of `dir`, which has the path `rel` in the list. `kind` is the kind that the
/// nearest folder above `dir` with a kind name gives. A name that starts with a dot is skipped.
fn visit(dir: &Path, rel: &str, kind: Option<Kind>, walk: &mut Walk) {
    let entries = match read_entries(dir) {
        Ok(entries) => entries,
        Err(e) => {
            walk.wrong.push((
                rel.to_string(),
                format!("{rel}: cannot read the folder: {e}"),
            ));
            return;
        }
    };
    let mut children = Vec::new();
    // A folder with a name that is not clear gets one line, and its names are not used.
    let mut unclear = None;
    for entry in entries {
        let name = entry.file_name();
        if name.as_encoded_bytes().first() == Some(&b'.') {
            continue;
        }
        match name.to_str() {
            Some(text) if !text.chars().any(char::is_control) => {
                children.push((text.to_string(), entry));
            }
            Some(_) => {
                unclear.get_or_insert("a name in this folder has a control character");
            }
            None => unclear = Some("a name in this folder is not UTF-8"),
        }
    }
    if let Some(reason) = unclear {
        walk.wrong
            .push((rel.to_string(), format!("{rel}: {reason}")));
    }
    for (name, entry) in children {
        let child = format!("{rel}/{name}");
        let meta = match entry.metadata() {
            Ok(meta) => meta,
            Err(e) => {
                walk.wrong
                    .push((child.clone(), format!("{child}: cannot read: {e}")));
                continue;
            }
        };
        if meta.file_type().is_symlink() || is_reparse_point(&meta) {
            walk.wrong.push((
                child.clone(),
                format!("{child}: is a link, and chips does not follow a link"),
            ));
        } else if meta.is_dir() {
            visit(&entry.path(), &child, folder_kind(&name).or(kind), walk);
        } else if name.ends_with(".md") {
            match kind {
                Some(kind) => walk.docs.push(Doc {
                    rel: child,
                    disk: entry.path(),
                    name,
                    kind,
                }),
                None if name.starts_with("RQ-") || name.starts_with("DD-") => {
                    walk.wrong.push((
                        child.clone(),
                        format!("{child}: no folder requirements, decisions or lenses above it"),
                    ));
                }
                None => {}
            }
        }
    }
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

/// Whether `meta` is a reparse point, such as a junction. Windows makes these, and a junction is a
/// link too. Other computers have none.
#[cfg(windows)]
fn is_reparse_point(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    // FILE_ATTRIBUTE_REPARSE_POINT
    meta.file_attributes() & 0x400 != 0
}

#[cfg(not(windows))]
fn is_reparse_point(_: &fs::Metadata) -> bool {
    false
}
