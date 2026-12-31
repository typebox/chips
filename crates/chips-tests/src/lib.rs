//! The list of `chips tests <folder>`: each requirement of `chips find`, with each scenario below the
//! folder `features` of `<folder>` whose tag names it. chips reads the tags only, and it runs no
//! test. The command `chips verdicts` uses the same list through [`list`].

mod gherkin;

use chips_core::{MAX_LEN, TreeFile, entry_named, file_bytes, refusal_message, text_of, walk_tree};
use chips_plugin::{Exit, Plugin, report};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips tests <folder>";

/// The tests of each requirement, as the id, the path and the line of each one.
type Places = BTreeSet<(String, String, usize)>;

/// The bytes of each file with a test, by its path in the list.
type Files = BTreeMap<String, Vec<u8>>;

/// The lines of the scenarios of a file, each with the ids that its tags name.
type Scenarios = BTreeSet<(usize, String)>;

/// One test of a requirement: a scenario whose tag names it.
pub struct Test {
    /// The path of its file in the list, such as `features/house.feature`.
    pub path: String,
    /// The number of the line of the scenario, from 1.
    pub line: usize,
}

/// One requirement of the list, with its tests.
pub struct Requirement {
    /// The id, such as `RQ-one-door`.
    pub id: String,
    /// The tests that name it, in the order of their paths, then of their lines.
    pub tests: Vec<Test>,
}

/// The list of `chips tests`: the requirements, and the bytes of each file that has a test.
pub struct Listing {
    /// Each requirement, in the order of the bytes of the ids.
    pub requirements: Vec<Requirement>,
    /// The bytes of each file with a test, by its path in the list.
    pub files: BTreeMap<String, Vec<u8>>,
}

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
        let listing = match list(Path::new(folder)) {
            Ok(listing) => listing,
            Err(lines) => return report(err, &lines),
        };
        for req in &listing.requirements {
            if req.tests.is_empty() {
                writeln!(out, "{}", req.id)?;
            }
            for test in &req.tests {
                writeln!(out, "{}  {}:{}", req.id, test.path, test.line)?;
            }
        }
        Ok(Exit::Pass)
    }
}

/// Lists each requirement of `chips find` with the tests that name it, and reads each file that has
/// a test once.
///
/// # Errors
///
/// The lines for standard error, when chips cannot give the list. Then no file of the list is read
/// again.
pub fn list(folder: &Path) -> Result<Listing, Vec<String>> {
    // The list of day 9 comes first. When it has no list, its messages are the only ones.
    let rows = chips_find::find(folder)?;
    let ids: HashSet<&str> = rows.iter().map(|(id, _)| id.as_str()).collect();
    let (places, files) = tagged(folder, &ids)?;
    let requirements = rows
        .iter()
        .map(|(id, _)| {
            let tests = places
                .range((id.clone(), String::new(), 0)..)
                .take_while(|(tagged, _, _)| tagged == id)
                .map(|(_, path, line)| Test {
                    path: path.clone(),
                    line: *line,
                })
                .collect();
            Requirement {
                id: id.clone(),
                tests,
            }
        })
        .collect();
    Ok(Listing {
        requirements,
        files,
    })
}

/// The scenarios whose tags name a requirement: the id, the path and the line of each one, in the
/// order of the bytes of the ids, then of the paths, then of the lines. It also gives the bytes of
/// each file with one of them. When a file is wrong, or when `features` is not a folder, it gives
/// the lines for standard error instead.
fn tagged(folder: &Path, ids: &HashSet<&str>) -> Result<(Places, Files), Vec<String>> {
    let features = match entry_named(folder, "features") {
        Ok(Some(path)) if path.is_dir() => path,
        Ok(Some(_)) => return Err(vec!["features: is not a folder".to_string()]),
        Ok(None) => return Ok((Places::new(), Files::new())),
        Err(e) => return Err(vec![format!("features: cannot read the folder: {e}")]),
    };
    let tree = walk_tree(&features, "features");
    let mut wrong = tree.wrong;
    let mut places = BTreeSet::new();
    let mut files = BTreeMap::new();
    for file in tree.files.iter().filter(|f| f.name.ends_with(".feature")) {
        match read_feature(file, ids) {
            Ok((bytes, scenarios)) => {
                if !scenarios.is_empty() {
                    files.insert(file.rel.clone(), bytes);
                }
                places.extend(
                    scenarios
                        .into_iter()
                        .map(|(line, id)| (id, file.rel.clone(), line)),
                );
            }
            Err(line) => wrong.push((file.rel.clone(), line)),
        }
    }
    if !wrong.is_empty() {
        wrong.sort_by(|a, b| a.0.cmp(&b.0));
        return Err(wrong.into_iter().map(|(_, line)| line).collect());
    }
    Ok((places, files))
}

/// Reads one file of Gherkin. It returns the bytes of the file, and the line of each scenario with
/// each id that its tags name. A file that chips refuses gives its line for standard error.
fn read_feature(file: &TreeFile, ids: &HashSet<&str>) -> Result<(Vec<u8>, Scenarios), String> {
    let shown = &file.rel;
    let bytes = file_bytes(&file.disk, MAX_LEN)
        .map_err(|e| format!("{shown}: cannot read the file: {e}"))?;
    let text = text_of(&bytes).map_err(|refusal| refusal_message(shown, &refusal))?;
    let scenarios =
        gherkin::scenarios(text, ids).map_err(|refusal| refusal_message(shown, &refusal))?;
    Ok((bytes, scenarios))
}
