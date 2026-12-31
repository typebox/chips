//! Walks a folder of a repository, such as `docs` or `features`. The walk gives each file below the
//! folder with its path in the list. Each name, folder or link that chips refuses is a line for
//! standard error.

use std::fs::{self, DirEntry};
use std::io;
use std::path::{Path, PathBuf};

/// A file below the folder that a walk starts from.
#[derive(Debug)]
pub struct TreeFile {
    /// The path in the list, with `/` between its parts, such as `docs/requirements/RQ-one-door.md`.
    pub rel: String,
    /// The path on disk.
    pub disk: PathBuf,
    /// The name of the file, such as `RQ-one-door.md`.
    pub name: String,
}

/// What a walk has found: each file, and each wrong name, folder or link with its line.
#[derive(Default)]
pub struct Tree {
    /// Each file that the walk does not refuse. The order is that of the computer, so sort them.
    pub files: Vec<TreeFile>,
    /// Each line for standard error, with the path of its file or folder first.
    pub wrong: Vec<(String, String)>,
}

/// Walks the folder `dir`, whose path in the list is `rel`, and each folder below it.
///
/// A name that starts with a dot is skipped, and so is what is below it. A link is refused. A
/// folder that has a name that is not UTF-8, has a control character, or ends with a dot or a space
/// gets one line, and those names are not used. The folder `dir` itself can be a link.
pub fn walk_tree(dir: &Path, rel: &str) -> Tree {
    let mut tree = Tree::default();
    // The folders that still wait, each with its path and its path in the list. A list instead of
    // a call for each folder, so that a deep folder does not overflow the stack.
    let mut waiting = vec![(dir.to_path_buf(), rel.to_string())];
    while let Some((dir, rel)) = waiting.pop() {
        visit(&dir, &rel, &mut tree, &mut waiting);
    }
    tree
}

/// The path of the entry of `dir` with exactly the name `name`, when there is one. The names are
/// compared byte by byte, so `Features` is not `features`, also where the computer finds both.
///
/// # Errors
///
/// The error of reading `dir`.
pub fn entry_named(dir: &Path, name: &str) -> io::Result<Option<PathBuf>> {
    let entries = read_entries(dir)?;
    Ok(entries
        .iter()
        .find(|e| e.file_name().as_os_str() == name)
        .map(DirEntry::path))
}

/// The entries of `dir`. One entry that cannot be read is an error for the whole folder.
fn read_entries(dir: &Path) -> io::Result<Vec<DirEntry>> {
    fs::read_dir(dir).and_then(|entries| entries.collect())
}

/// The reason that a name, which is UTF-8, is not clear. It is `None` for a clear name. Windows
/// drops a dot or a space at the end of a name, so a program that opens `notes.` gets `notes`.
fn unclear_reason(name: &str) -> Option<&'static str> {
    if name.chars().any(char::is_control) {
        Some("a name in this folder has a control character")
    } else if name.ends_with(['.', ' ']) {
        Some("a name in this folder ends with a dot or a space")
    } else {
        None
    }
}

/// Looks at each entry of `dir`, which has the path `rel` in the list. Each folder below it is put
/// in `waiting`, to be looked at later.
fn visit(dir: &Path, rel: &str, tree: &mut Tree, waiting: &mut Vec<(PathBuf, String)>) {
    let entries = match read_entries(dir) {
        Ok(entries) => entries,
        Err(e) => {
            tree.wrong.push((
                rel.to_string(),
                format!("{rel}: cannot read the folder: {e}"),
            ));
            return;
        }
    };
    let mut children = Vec::new();
    // A folder with a name that is not clear gets one line, and its unclear names are not used.
    let mut unclear = None;
    for entry in entries {
        let name = entry.file_name();
        if name.as_encoded_bytes().first() == Some(&b'.') {
            continue;
        }
        match name.to_str() {
            Some(text) => match unclear_reason(text) {
                None => children.push((text.to_string(), entry)),
                Some(reason) => {
                    unclear.get_or_insert(reason);
                }
            },
            None => unclear = Some("a name in this folder is not UTF-8"),
        }
    }
    if let Some(reason) = unclear {
        tree.wrong
            .push((rel.to_string(), format!("{rel}: {reason}")));
    }
    for (name, entry) in children {
        let child = format!("{rel}/{name}");
        let meta = match entry.metadata() {
            Ok(meta) => meta,
            Err(e) => {
                tree.wrong
                    .push((child.clone(), format!("{child}: cannot read: {e}")));
                continue;
            }
        };
        if meta.file_type().is_symlink() {
            tree.wrong.push((
                child.clone(),
                format!("{child}: is a link, and chips does not follow a link"),
            ));
        } else if meta.is_dir() {
            waiting.push((entry.path(), child));
        } else {
            tree.files.push(TreeFile {
                rel: child,
                disk: entry.path(),
                name,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::unclear_reason;

    #[test]
    fn a_dot_or_a_space_at_the_end_is_unclear_and_one_inside_is_not() {
        assert!(unclear_reason("notes.").is_some());
        assert!(unclear_reason("a.txt ").is_some());
        assert!(unclear_reason("deep. x").is_none());
        assert!(unclear_reason("a .txt").is_none());
        assert!(unclear_reason("a\u{7}b").is_some());
    }
}
