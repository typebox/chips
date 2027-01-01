//! The list of `chips tests <folder>`: each requirement of `chips find`, with each scenario below the
//! folder `features` of `<folder>` whose tag names it. chips reads the tags only, and it runs no
//! test. The command `chips verdicts` uses the same list through [`list`]. The commands
//! `chips rust-tests` and `chips python-tests` use the same walk, messages and list through
//! [`tests_of`] and [`command`].
//! The command `chips dotnet-tests` uses [`tests_of_together`], because a tag of one file can need
//! a constant of another file.
//!
//! Each command that finds tests has two parts. The first one is `chips find`, which gives the
//! requirements. The second one, a [`Finder`], gets those requirements and gives their tests. The
//! approvals of day 20 take the second part of each command, so that they read each file once.

mod gherkin;

use chips_core::{
    MAX_LEN, Refusal, TreeFile, entry_named, file_bytes, refusal_message, text_of, walk_tree,
};
use chips_plugin::{Exit, Plugin, report};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips tests <folder>";

/// The tests of each requirement, as the id, the path and the line of each one.
type Places = BTreeSet<(String, String, usize)>;

/// The lines that a command refuses, each with the path of its file first. The path is kept apart
/// from the line, because when two commands refuse one path, only the line of the first stays.
pub type Wrong = Vec<(String, String)>;

/// The second part of a command that finds tests. It gets the folder and the ids of the requirements
/// that `chips find` read, and it gives the tests of those requirements, or each line that it
/// refuses.
pub type Finder = fn(&Path, &HashSet<&str>) -> Result<Listing, Wrong>;

/// The bytes of each file with a test, by its path in the list.
type Files = BTreeMap<String, Vec<u8>>;

/// The lines of the tests of a file, each with the ids that its tags name. A test is a scenario
/// of Gherkin, a function in Rust, a method in C# or a function in Python, and its line is the line
/// that a person looks for.
pub type TaggedTests = BTreeSet<(usize, String)>;

/// Reads one file of a list. It gives the line of each test with each id that its tags name, or
/// the reason that chips refuses the file. `ids` are the ids of the requirements of the list. The
/// text it gets has no U+FEFF at its start, for any reader.
pub type Scan = fn(&str, &HashSet<&str>) -> Result<TaggedTests, Refusal>;

/// Reads all texts of a list at once. It gives one result for each text, in the same order. The
/// result for one text can depend on the others, because a tag can need a constant of another text.
pub type ScanAll<'f> = dyn Fn(&[&str], &HashSet<&str>) -> Vec<Result<TaggedTests, Refusal>> + 'f;

/// One test of a requirement, whose tag names it: a scenario of Gherkin, a function in Rust, a
/// method in C# or a function in Python.
pub struct Test {
    /// The path of its file in the list, such as `features/house.feature`.
    pub path: String,
    /// The number of the line of the test, from 1.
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
        command(USAGE, self.summary(), args, out, err, list)
    }
}

/// Runs a command that prints the list of [`Listing`]. `usage` is its usage line, and `summary`
/// its line for the help. `lister` makes the list from the folder.
///
/// # Errors
///
/// An error of writing to `out` or `err`.
pub fn command(
    usage: &str,
    summary: &str,
    args: &[OsString],
    out: &mut dyn Write,
    err: &mut dyn Write,
    lister: fn(&Path) -> Result<Listing, Vec<String>>,
) -> io::Result<Exit> {
    if let [arg] = args
        && arg == "--help"
    {
        writeln!(out, "Usage: {usage}\n\n{summary}")?;
        return Ok(Exit::Pass);
    }
    let [folder] = args else {
        writeln!(err, "chips: usage: {usage}")?;
        return Ok(Exit::Usage);
    };
    let listing = match lister(Path::new(folder)) {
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

/// Lists each requirement of `chips find` with the tests that name it, and reads each file that has
/// a test once. The tests are the scenarios of Gherkin below `features`.
///
/// # Errors
///
/// The lines for standard error, when chips cannot give the list.
pub fn list(folder: &Path) -> Result<Listing, Vec<String>> {
    from_find(folder, tests_for)
}

/// The second part of `chips tests`: the scenarios below `features` that name each of `ids`.
///
/// # Errors
///
/// The lines that chips refuses, each with its path.
pub fn tests_for(folder: &Path, ids: &HashSet<&str>) -> Result<Listing, Wrong> {
    tests_of(folder, ids, &["features"], ".feature", gherkin::scenarios)
}

/// The first part and the second part of a command that finds tests: `chips find` gives the
/// requirements, and `finder` gives their tests. The lines of the second part are the lines of the
/// command.
///
/// # Errors
///
/// The lines for standard error, when chips cannot give the list.
pub fn from_find(folder: &Path, finder: Finder) -> Result<Listing, Vec<String>> {
    // The list of day 9 comes first. When it has no list, its messages are the only ones.
    let rows = chips_find::find(folder)?;
    let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    finder(folder, &ids).map_err(|wrong| wrong.into_iter().map(|(_, line)| line).collect())
}

/// The tests of the requirements `ids`, in files below `dirs` whose names end with `ext`. Each file
/// is read with `scan`, one file at a time.
///
/// # Errors
///
/// The lines that chips refuses, each with its path.
pub fn tests_of(
    folder: &Path,
    ids: &HashSet<&str>,
    dirs: &[&str],
    ext: &str,
    scan: Scan,
) -> Result<Listing, Wrong> {
    tests_of_together(folder, ids, dirs, ext, &|texts, ids| {
        texts.iter().map(|text| scan(text, ids)).collect()
    })
}

/// The same as [`tests_of`], but all files are read together first, and `scan` gets all their
/// texts at once, so a tag can need a constant of another file.
///
/// # Errors
///
/// The lines that chips refuses, each with its path.
pub fn tests_of_together(
    folder: &Path,
    ids: &HashSet<&str>,
    dirs: &[&str],
    ext: &str,
    scan: &ScanAll<'_>,
) -> Result<Listing, Wrong> {
    let (places, files) = tagged(folder, dirs, ext, scan, ids)?;
    let mut sorted: Vec<&str> = ids.iter().copied().collect();
    sorted.sort_unstable();
    let requirements = sorted
        .into_iter()
        .map(|id| {
            let tests = places
                .range((id.to_string(), String::new(), 0)..)
                .take_while(|(tagged, _, _)| tagged == id)
                .map(|(_, path, line)| Test {
                    path: path.clone(),
                    line: *line,
                })
                .collect();
            Requirement {
                id: id.to_string(),
                tests,
            }
        })
        .collect();
    Ok(Listing {
        requirements,
        files,
    })
}

/// The tests whose tags name a requirement: the id, the path and the line of each one, in the
/// order of the bytes of the ids, then of the paths, then of the lines. It also gives the bytes of
/// each file with one of them. When a file is wrong, or when a folder is not a folder, it gives the
/// lines for standard error instead.
fn tagged(
    folder: &Path,
    dirs: &[&str],
    ext: &str,
    scan: &ScanAll<'_>,
    ids: &HashSet<&str>,
) -> Result<(Places, Files), Wrong> {
    let mut wrong: Wrong = Vec::new();
    // Every file is read and checked as text first, because a tag can need a constant of another
    // file. Each kept file keeps its path and its text, with the U+FEFF at its start if it has one.
    let mut kept: Vec<(String, String)> = Vec::new();
    for dir in dirs {
        let path = match entry_named(folder, dir) {
            Ok(Some(path)) if path.is_dir() => path,
            Ok(Some(_)) => {
                wrong.push((dir.to_string(), format!("{dir}: is not a folder")));
                continue;
            }
            Ok(None) => continue,
            Err(e) => {
                wrong.push((
                    dir.to_string(),
                    format!("{dir}: cannot read the folder: {e}"),
                ));
                continue;
            }
        };
        let tree = walk_tree(&path, dir);
        wrong.extend(tree.wrong);
        for file in tree.files.iter().filter(|f| f.name.ends_with(ext)) {
            match read_text(file) {
                Ok(text) => kept.push((file.rel.clone(), text)),
                Err(line) => wrong.push((file.rel.clone(), line)),
            }
        }
    }
    // The reader gets each text without its U+FEFF at the start, for any reader.
    let results = {
        let texts: Vec<&str> = kept
            .iter()
            .map(|(_, text)| text.strip_prefix('\u{feff}').unwrap_or(text))
            .collect();
        scan(&texts, ids)
    };
    if results.len() != kept.len() {
        let line = format!(
            "chips: the reader gave {} answers for {} files",
            results.len(),
            kept.len()
        );
        return Err(vec![("chips".to_string(), line)]);
    }
    let mut places = BTreeSet::new();
    let mut files = BTreeMap::new();
    for ((rel, text), result) in kept.into_iter().zip(results) {
        match result {
            Ok(tests) => {
                if !tests.is_empty() {
                    files.insert(rel.clone(), text.into_bytes());
                }
                places.extend(tests.into_iter().map(|(line, id)| (id, rel.clone(), line)));
            }
            Err(refusal) => wrong.push((rel.clone(), refusal_message(&rel, &refusal))),
        }
    }
    if !wrong.is_empty() {
        wrong.sort();
        return Err(wrong);
    }
    Ok((places, files))
}

/// Reads one file of a list and checks that it is text. It gives its text, with its U+FEFF at the
/// start if it has one, or the line for standard error when chips cannot read or refuses the file.
fn read_text(file: &TreeFile) -> Result<String, String> {
    let bytes = file_bytes(&file.disk, MAX_LEN)
        .map_err(|e| format!("{}: cannot read the file: {e}", file.rel))?;
    match text_of(&bytes) {
        Ok(text) => Ok(text.to_string()),
        Err(refusal) => Err(refusal_message(&file.rel, &refusal)),
    }
}
