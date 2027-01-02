//! Walks the folder `docs` of one folder. Each document has a place that says what it is. The
//! list has the requirements, and only when no file is wrong.

use chips_core::{
    MAX_LEN, Tree, TreeFile, entry_named, file_bytes, read_requirement, refusal_message,
    sha256_hex, walk_tree,
};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// One reason that `find` gives for no list. Its line says what is wrong, and the variant says
/// what the line is about. A caller that prints the lines of two folders needs to know this, since
/// only some lines start with a path of the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// About the folder that the caller named, as a whole: the folder itself cannot be read, it has
    /// no folder `docs`, or it has no requirement below `docs`. The line starts with the folder as
    /// the caller wrote it, such as `before: there is no folder docs`.
    Named(String),
    /// About a file or a folder below `docs`, or about `docs` itself, which `find` refuses. The line
    /// starts with the path in the list, such as `docs/epics/house/requirements/RQ-one-door.md:2: `
    /// or `docs: cannot read the folder: ...`.
    Below(String),
}

/// The lines of the problems, in their order, for standard error.
fn texts(problems: Vec<Problem>) -> Vec<String> {
    problems
        .into_iter()
        .map(|problem| match problem {
            Problem::Named(line) | Problem::Below(line) => line,
        })
        .collect()
}

/// A requirement of the list: its id, its path, the SHA-256 of the bytes that `find` read, and the
/// path on the disk of the same file, so that a caller reads the file without searching for it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Row {
    /// The id, such as `RQ-one-door`.
    pub id: String,
    /// The path in the list, such as `docs/epics/house/requirements/RQ-one-door.md`.
    pub path: String,
    /// The SHA-256 of the requirement, as 64 lowercase hex digits.
    pub sha256: String,
    /// The path on the disk of the same file.
    pub disk: PathBuf,
}

/// What a document is. The nearest folder above it with one of these names decides.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Requirement,
    Decision,
    Lens,
}

/// A document of the list: a requirement, a decision or a lens, with its path and its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    /// The path in the list, such as `docs/epics/house/requirements/RQ-one-door.md`.
    pub path: String,
    /// The path on disk, which the caller opens to read the document.
    pub disk: PathBuf,
}

/// A file with a name that ends with `.md`, below `docs`, with its kind.
struct Doc {
    file: TreeFile,
    kind: Kind,
}

/// Finds the requirements below the folder `docs` of `folder`. It returns each requirement, in the
/// order of the bytes of the ids.
///
/// When a file is wrong, or when there is no requirement, it returns the lines for standard error
/// instead, in the order of the bytes of the paths. Each wrong file has one line.
///
/// # Errors
///
/// The lines for standard error, when chips cannot give a list.
pub fn find(folder: &Path) -> Result<Vec<Row>, Vec<String>> {
    list(folder).map_err(texts)
}

/// The same as [`find`], but each reason says what it is about. See [`Problem`].
///
/// # Errors
///
/// The problems, when chips cannot give a list. They are in the order that `find` prints them.
pub fn list(folder: &Path) -> Result<Vec<Row>, Vec<Problem>> {
    check_folder(folder).map(|(_, rows)| rows)
}

/// Returns each document below the folder `docs` of `folder`, requirements, decisions and lenses,
/// in the order of the bytes of the paths. The same checks as [`find`] run first, so a folder
/// without a requirement gives no documents either.
///
/// # Errors
///
/// The same lines for standard error as [`find`].
pub fn documents(folder: &Path) -> Result<Vec<Document>, Vec<String>> {
    check_folder(folder).map(|(docs, _)| docs).map_err(texts)
}

/// Checks each document below `docs` of `folder`, and gives the documents and the requirements.
fn check_folder(folder: &Path) -> Result<(Vec<Document>, Vec<Row>), Vec<Problem>> {
    let shown = folder.display();
    let docs = match entry_named(folder, "docs") {
        Ok(Some(path)) if path.is_dir() => path,
        Ok(_) => {
            return Err(vec![Problem::Named(format!(
                "{shown}: there is no folder docs"
            ))]);
        }
        Err(e) => {
            return Err(vec![Problem::Named(format!(
                "{shown}: cannot read the folder: {e}"
            ))]);
        }
    };
    let Tree { files, mut wrong } = walk_tree(&docs, "docs");
    let mut candidates = Vec::new();
    for file in files {
        if !file.name.ends_with(".md") {
            continue;
        }
        match kind_of(&file.rel) {
            Some(kind) => candidates.push(Doc { file, kind }),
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
    let names: HashSet<&str> = candidates
        .iter()
        .filter(|d| d.kind != Kind::Lens)
        .map(|d| d.file.name.as_str())
        .collect();
    let mut ids: HashMap<&str, usize> = HashMap::new();
    for doc in candidates.iter().filter(|d| d.kind != Kind::Lens) {
        *ids.entry(stem(&doc.file.name)).or_default() += 1;
    }
    let mut rows = Vec::new();
    for doc in &candidates {
        let shared =
            doc.kind != Kind::Lens && ids.get(stem(&doc.file.name)).is_some_and(|n| *n > 1);
        let rel = &doc.file.rel;
        match check(doc, &names) {
            Err(line) => wrong.push((rel.clone(), line)),
            Ok(_) if shared => {
                wrong.push((rel.clone(), format!("{rel}: another document has this id")));
            }
            Ok(Some(row)) => rows.push(row),
            Ok(None) => {}
        }
    }
    if !wrong.is_empty() {
        wrong.sort();
        return Err(wrong
            .into_iter()
            .map(|(_, line)| Problem::Below(line))
            .collect());
    }
    if rows.is_empty() {
        return Err(vec![Problem::Named(format!(
            "{shown}: there is no requirement below docs"
        ))]);
    }
    let mut docs: Vec<Document> = candidates
        .iter()
        .map(|doc| Document {
            path: doc.file.rel.clone(),
            disk: doc.file.disk.clone(),
        })
        .collect();
    docs.sort_by(|a, b| a.path.cmp(&b.path));
    rows.sort();
    Ok((docs, rows))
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

/// Checks one document. It returns its row when it is a requirement, and the line for standard
/// error when chips refuses it.
fn check(doc: &Doc, names: &HashSet<&str>) -> Result<Option<Row>, String> {
    let rel = &doc.file.rel;
    let name = &doc.file.name;
    match doc.kind {
        Kind::Lens if names.contains(name.as_str()) => Ok(None),
        Kind::Lens => Err(format!(
            "{rel}: no requirement or decision has this file name"
        )),
        Kind::Decision if name.starts_with("DD-") => Ok(None),
        Kind::Decision => Err(format!("{rel}: the name of a decision starts with DD-")),
        Kind::Requirement => {
            let text = file_bytes(&doc.file.disk, MAX_LEN)
                .map_err(|e| format!("{rel}: cannot read the file: {e}"))?;
            let req = read_requirement(&text).map_err(|refusal| refusal_message(rel, &refusal))?;
            // The id is ASCII, because the reader checks it.
            let id = String::from_utf8_lossy(req.id).into_owned();
            if *name != format!("{id}.md") {
                return Err(format!("{rel}: the name is not its id and .md"));
            }
            // The fingerprint comes from the bytes that were read, so that no file is read twice.
            let sha256 =
                sha256_hex(&text[..]).map_err(|e| format!("{rel}: cannot read the file: {e}"))?;
            Ok(Some(Row {
                id,
                path: rel.clone(),
                sha256,
                disk: doc.file.disk.clone(),
            }))
        }
    }
}

/// The name of a file without `.md`. It is the id of a document.
fn stem(name: &str) -> &str {
    name.strip_suffix(".md").unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A folder for one test, below the target folder of this build. It is made empty first.
    fn test_folder(name: &str) -> PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/find-tests");
        let folder = folder.join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_folder_without_docs_is_a_problem_of_the_folder_itself() {
        let folder = test_folder("no-docs");
        assert_eq!(
            list(&folder),
            Err(vec![Problem::Named(format!(
                "{}: there is no folder docs",
                folder.display()
            ))])
        );
    }

    #[test]
    fn a_wrong_file_below_docs_is_a_problem_of_a_file() {
        let folder = test_folder("wrong-file");
        let requirements = folder.join("docs/epics/house/requirements");
        fs::create_dir_all(&requirements).unwrap();
        fs::write(requirements.join("RQ-one-door.md"), "no header here\n").unwrap();
        let problems = list(&folder).unwrap_err();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            matches!(&problems[0], Problem::Below(line) if line.starts_with("docs/epics/house/requirements/RQ-one-door.md")),
            "{problems:?}"
        );
    }
}
