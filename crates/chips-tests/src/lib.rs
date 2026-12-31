//! The command `chips tests <folder>`: prints each requirement of `chips find`, and each scenario
//! below the folder `features` of `<folder>` whose tag names it. chips reads the tags only, and it
//! runs no test.

mod gherkin;

use chips_core::{MAX_LEN, Refusal, TreeFile, entry_named, file_bytes, refusal_message, walk_tree};
use chips_plugin::{Exit, Plugin};
use std::collections::{BTreeSet, HashSet};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips tests <folder>";

/// The plugin of `chips tests`.
pub struct Tests;

impl Plugin for Tests {
    fn name(&self) -> &'static str {
        "tests"
    }

    fn summary(&self) -> &'static str {
        "Print each requirement and each scenario whose tag names it, below a folder"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        let folder = Path::new(folder);
        // The list of day 9 comes first. When it has no list, its messages are the only ones.
        let rows = match chips_find::find(folder) {
            Ok(rows) => rows,
            Err(lines) => return report(err, &lines),
        };
        let ids: HashSet<&str> = rows.iter().map(|(id, _)| id.as_str()).collect();
        let places = match tagged(folder, &ids) {
            Ok(places) => places,
            Err(lines) => return report(err, &lines),
        };
        for (id, _) in &rows {
            let mut lines = places
                .range((id.clone(), String::new(), 0)..)
                .take_while(|(tagged, _, _)| tagged == id)
                .peekable();
            if lines.peek().is_none() {
                writeln!(out, "{id}")?;
            }
            for (_, path, line) in lines {
                writeln!(out, "{id}  {path}:{line}")?;
            }
        }
        Ok(Exit::Pass)
    }
}

/// Writes each line of `lines` to standard error, and ends with [`Exit::Error`].
fn report(err: &mut dyn Write, lines: &[String]) -> io::Result<Exit> {
    for line in lines {
        writeln!(err, "{line}")?;
    }
    Ok(Exit::Error)
}

/// The scenarios whose tags name a requirement: the id, the path and the line of each one, in the
/// order of the bytes of the ids, then of the paths, then of the lines. When a file is wrong, or
/// when `features` is not a folder, it gives the lines for standard error instead.
fn tagged(
    folder: &Path,
    ids: &HashSet<&str>,
) -> Result<BTreeSet<(String, String, usize)>, Vec<String>> {
    let features = match entry_named(folder, "features") {
        Ok(Some(path)) if path.is_dir() => path,
        Ok(Some(_)) => return Err(vec!["features: is not a folder".to_string()]),
        Ok(None) => return Ok(BTreeSet::new()),
        Err(e) => return Err(vec![format!("features: cannot read the folder: {e}")]),
    };
    let tree = walk_tree(&features, "features");
    let mut wrong = tree.wrong;
    let mut places = BTreeSet::new();
    for file in tree.files.iter().filter(|f| f.name.ends_with(".feature")) {
        match read_feature(file, ids) {
            Ok(scenarios) => places.extend(
                scenarios
                    .into_iter()
                    .map(|(line, id)| (id, file.rel.clone(), line)),
            ),
            Err(line) => wrong.push((file.rel.clone(), line)),
        }
    }
    if !wrong.is_empty() {
        wrong.sort_by(|a, b| a.0.cmp(&b.0));
        return Err(wrong.into_iter().map(|(_, line)| line).collect());
    }
    Ok(places)
}

/// Reads one file of Gherkin. It returns the line of each scenario with each id that its tags
/// name. A file that chips refuses gives its line for standard error.
fn read_feature(file: &TreeFile, ids: &HashSet<&str>) -> Result<Vec<(usize, String)>, String> {
    let shown = &file.rel;
    let text = file_bytes(&file.disk, MAX_LEN)
        .map_err(|e| format!("{shown}: cannot read the file: {e}"))?;
    if text.len() > MAX_LEN {
        let refusal = Refusal::Document("the file is larger than 1 MiB");
        return Err(refusal_message(shown, &refusal));
    }
    let Ok(text) = std::str::from_utf8(&text) else {
        let refusal = Refusal::Document("the file is not UTF-8");
        return Err(refusal_message(shown, &refusal));
    };
    gherkin::scenarios(text, ids).map_err(|refusal| refusal_message(shown, &refusal))
}
