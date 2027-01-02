//! The approvals of day 20: a person says yes to the exact text of a requirement and its tests.
//!
//! The command `chips approval <folder> <id>` prints the four lines of an approval for the files of
//! today. It signs nothing. The gate question of the folder `chips.approvals` asks, for each
//! requirement, whether a person in the list of signers approved the text that is there now. The
//! tests come from the parts of the four commands that find them, which the build gives here.

use chips_core::{
    APPROVAL_MAX, APPROVAL_PURPOSE, Refusal, is_id, list_of, parse_signers, read_approval,
    sha256_hex,
};
use chips_gate::check_signed;
use chips_lock::{Kind, read_folder, read_signatures};
use chips_plugin::{Answer, Exit, GateQuestion, Input, Line, Plugin, report};
use chips_tests::{Finder, Listing, Wrong};
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips approval <folder> <id>";

/// The kind of the folder `chips.approvals`: one approval for each requirement, with a signature.
const APPROVALS: Kind<ApprovalValues> = Kind {
    name: "chips.approvals",
    noun: "approval",
    words: "the approvals folder",
    max: APPROVAL_MAX,
    signed: true,
    read: read_approval_values,
};

/// The values of an approval of the folder, as the question compares them.
struct ApprovalValues {
    /// The SHA-256 of the requirement, as the approval has it.
    requirement_sha256: String,
    /// The SHA-256 of the list of the files with the tests, as the approval has it.
    tests_sha256: String,
}

/// The values of an approval, read from its bytes. The approval must be for the requirement `id`.
fn read_approval_values(text: &[u8], id: &str) -> Result<ApprovalValues, Refusal> {
    let approval = read_approval(text)?;
    if approval.requirement != id.as_bytes() {
        return Err(Refusal::Document("the approval is for another requirement"));
    }
    Ok(ApprovalValues {
        requirement_sha256: String::from_utf8_lossy(approval.requirement_sha256).into_owned(),
        tests_sha256: String::from_utf8_lossy(approval.tests_sha256).into_owned(),
    })
}

/// The tests of the list, as the approvals and the graph need them: the bytes of each file with a
/// test, and each test of each requirement with the path and the line that its finder gave.
pub struct Tests {
    /// The bytes of each file with a test, by its path in the list.
    files: BTreeMap<String, Vec<u8>>,
    /// The path and the line of each test of each requirement, in the order of the bytes of the
    /// paths, then of the lines. The fingerprint takes the distinct paths from it.
    places: BTreeMap<String, BTreeSet<(String, usize)>>,
}

impl Tests {
    /// Makes the tests of the lists that [`read_listings`] gave. A requirement that several lists
    /// name gets the tests of all of them.
    pub fn from_listings(listings: Vec<Listing>) -> Tests {
        let mut tests = Tests {
            files: BTreeMap::new(),
            places: BTreeMap::new(),
        };
        for listing in listings {
            for requirement in listing.requirements {
                let places = tests.places.entry(requirement.id).or_default();
                for test in requirement.tests {
                    places.insert((test.path, test.line));
                }
            }
            tests.files.extend(listing.files);
        }
        tests
    }

    /// Whether some test has the tag of the requirement `id`.
    pub fn has_test(&self, id: &str) -> bool {
        self.places.get(id).is_some_and(|places| !places.is_empty())
    }

    /// Each test of the requirement `id`, as its path and its line, in the order of the bytes of the
    /// paths, then of the lines. A requirement with no test gives nothing.
    pub fn places(&self, id: &str) -> Vec<(&str, usize)> {
        self.places
            .get(id)
            .into_iter()
            .flatten()
            .map(|(path, line)| (path.as_str(), *line))
            .collect()
    }

    /// The bytes of the file with a test at `path`, as they were read for the list. `None` for a path
    /// that is no file with a test. The audit puts these bytes in its request. The fingerprint of the
    /// tests is made from the same bytes, so the request and the trace compare the same text.
    pub fn file(&self, path: &str) -> Option<&[u8]> {
        self.files.get(path).map(Vec::as_slice)
    }

    /// The fingerprint of the list of the files with a test of the requirement `id`. The list has
    /// one line for each such file, with the fingerprint of its bytes and its path, in the order of
    /// the bytes of the paths. A requirement with no test has an empty list.
    pub fn fingerprint(&self, id: &str) -> io::Result<String> {
        // A file with two tests of the requirement is one row, so the paths are made distinct.
        let paths: BTreeSet<&str> = self
            .places
            .get(id)
            .into_iter()
            .flatten()
            .map(|(path, _)| path.as_str())
            .collect();
        let mut rows = Vec::new();
        for path in paths {
            let Some(bytes) = self.files.get(path) else {
                return Err(io::Error::other("a file with a test is not read"));
            };
            rows.push((sha256_hex(&bytes[..])?, path));
        }
        let files: Vec<(&str, &str)> = rows
            .iter()
            .map(|(fingerprint, path)| (fingerprint.as_str(), *path))
            .collect();
        // The backslash is refused before this, so each name has a line.
        let list = list_of(&files).ok_or_else(|| io::Error::other("a name has no line"))?;
        sha256_hex(&list[..])
    }
}

/// Finds the tests of the requirements `ids` with each finder. `ids` holds the ids of the
/// requirements that `chips find` read. A finder is the second part of one command that finds
/// tests, and it refuses a file, or a folder, with lines for standard error.
///
/// Each finder runs, even after another one refuses, so that the lines of every command are there.
/// When some finder refuses, the answer is its lines in the order of the finders, and two finders
/// that refuse one path give one line, the first one. When none refuses, a file with a test whose
/// path has a `\` is refused, with one line for each such path in the order of the paths.
///
/// Otherwise it gives one list for each finder, in the order of the finders. `chips shown` uses
/// these lists as they are, and [`read_tests`] joins them.
///
/// # Errors
///
/// The lines for standard error, when there is no answer about the tests.
pub fn read_listings(
    folder: &Path,
    ids: &HashSet<&str>,
    finders: &[Finder],
) -> Result<Vec<Listing>, Vec<String>> {
    let mut wrong: Wrong = Vec::new();
    let mut listings = Vec::new();
    for finder in finders {
        match finder(folder, ids) {
            Ok(listing) => listings.push(listing),
            Err(lines) => wrong.extend(lines),
        }
    }
    if !wrong.is_empty() {
        let mut seen = HashSet::new();
        let lines = wrong
            .into_iter()
            .filter(|(path, _)| seen.insert(path.clone()))
            .map(|(_, line)| line)
            .collect();
        return Err(lines);
    }
    // The paths of all lists are sorted together, so that the lines have one order.
    let backslashes: BTreeSet<&str> = listings
        .iter()
        .flat_map(|listing| listing.files.keys())
        .map(String::as_str)
        .filter(|path| path.contains('\\'))
        .collect();
    if !backslashes.is_empty() {
        return Err(backslashes
            .into_iter()
            .map(|path| format!("{path}: the name has a backslash, and a list cannot hold it"))
            .collect());
    }
    Ok(listings)
}

/// Finds the tests of the requirements `ids` with each finder, as [`read_listings`] does, and joins
/// the lists into [`Tests`]. `ids` holds the ids of the requirements that `chips find` read, and
/// `finders` are the second parts of the commands that find tests, in the order of the build.
///
/// # Errors
///
/// The lines for standard error, when there is no answer about the tests.
pub fn read_tests(
    folder: &Path,
    ids: &HashSet<&str>,
    finders: &[Finder],
) -> Result<Tests, Vec<String>> {
    read_listings(folder, ids, finders).map(Tests::from_listings)
}

/// The plugin of `chips approval`. It holds the finders of the build, which are the second parts of
/// the commands that find tests.
pub struct Approval<'a> {
    /// The second parts of the commands that find tests, in the order of the build.
    pub finders: &'a [Finder],
}

impl Plugin for Approval<'_> {
    fn name(&self) -> &'static str {
        "approval"
    }

    fn summary(&self) -> &'static str {
        "Print the four lines of the approval of a requirement, for the files of today. It signs nothing"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, id] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        // The id is checked before any file is read.
        let Some(id) = id.to_str().filter(|text| is_id(text.as_bytes())) else {
            writeln!(err, "id: the word is not the form of an id")?;
            return Ok(Exit::Usage);
        };
        let folder = Path::new(folder);
        // The list of day 9 comes first. When it has no list, its messages are the only ones.
        let rows = match chips_find::find(folder) {
            Ok(rows) => rows,
            Err(lines) => return report(err, &lines),
        };
        let Some(row) = rows.iter().find(|row| row.id == id) else {
            writeln!(
                err,
                "{id}: there is no requirement with this id in the list"
            )?;
            return Ok(Exit::Error);
        };
        let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
        let tests = match read_tests(folder, &ids, self.finders) {
            Ok(tests) => tests,
            Err(lines) => return report(err, &lines),
        };
        let tests_sha256 = tests.fingerprint(id)?;
        writeln!(out, "approval: 1")?;
        writeln!(out, "requirement: {id}")?;
        writeln!(out, "requirement-sha256: {}", row.sha256)?;
        writeln!(out, "tests-sha256: {tests_sha256}")?;
        Ok(Exit::Pass)
    }
}

/// The tests of the list, read at most one time for the gate questions of one run. The first
/// question that asks gets the result, and each later one gets the same result, so a file with a
/// test is opened one time. Each question gets the same lines for a refused test, and the full gate
/// prints each of them one time.
///
/// Every question of one run gets the same folder and the same ids, so the result of the first
/// question is right for all of them.
pub struct SharedTests<'a> {
    /// The second parts of the commands that find tests, in the order of the build.
    finders: &'a [Finder],
    /// The result of the first read, or nothing when no question has asked yet.
    read: OnceCell<Result<Tests, Vec<String>>>,
}

impl<'a> SharedTests<'a> {
    /// A store for the tests that these finders find. Nothing is read yet.
    pub fn new(finders: &'a [Finder]) -> Self {
        Self {
            finders,
            read: OnceCell::new(),
        }
    }

    /// The tests of the list, as [`read_tests`] gives them. The first call reads them, and a later
    /// call gives the same answer without opening a file again.
    ///
    /// # Errors
    ///
    /// The lines for standard error, when there is no answer about the tests.
    pub fn get(&self, folder: &Path, ids: &HashSet<&str>) -> Result<&Tests, &[String]> {
        self.read
            .get_or_init(|| read_tests(folder, ids, self.finders))
            .as_ref()
            .map_err(Vec::as_slice)
    }
}

/// The gate question of the folder `chips.approvals`. When there is such a folder, each requirement
/// needs an approval whose two fingerprints are those of today, and whose signature a listed person
/// made for the purpose `chips-approval`.
pub struct Approvals<'a> {
    /// The tests of the list, which the build shares with the other gate questions that need them.
    pub tests: &'a SharedTests<'a>,
}

impl GateQuestion for Approvals<'_> {
    fn folder(&self) -> &'static str {
        APPROVALS.name
    }

    /// Reads the folder, then the tests, and compares each approval with today. The tests are read
    /// only when the folder is there, and `read_folder` says whether it is, from the one listing that
    /// it makes. A folder that cannot be listed is a line in `unclear`, never a folder with no
    /// approval. A finding has the word of its point and its reason, and a yes has the name of the
    /// signer.
    fn ask(&self, input: &Input<'_>) -> Answer {
        let ids: HashSet<&str> = input
            .requirements
            .iter()
            .map(|req| req.id.as_str())
            .collect();
        let mut folder = read_folder(input.folder, &APPROVALS, &ids);
        if !folder.present {
            return Answer::default();
        }
        let signatures = read_signatures(&mut folder);
        let mut unclear: Vec<String> = folder.problems.into_iter().map(|(_, line)| line).collect();
        let tests = match self.tests.get(input.folder, &ids) {
            Ok(tests) => tests,
            Err(lines) => {
                unclear.extend(lines.iter().cloned());
                return Answer {
                    unclear,
                    ..Answer::default()
                };
            }
        };
        if !unclear.is_empty() {
            return Answer {
                unclear,
                ..Answer::default()
            };
        }
        let signers = parse_signers(input.signers).unwrap_or_default();
        let (mut findings, mut yes) = (Vec::new(), Vec::new());
        for req in input.requirements {
            let id = req.id.as_str();
            let mut points: Vec<(&str, String)> = Vec::new();
            let mut approved = None;
            match folder.docs.get(id) {
                None => points.push(("approval", "nobody approved this requirement".into())),
                Some(stored) => {
                    if stored.values.requirement_sha256 != req.sha256 {
                        points.push((
                            "approval-requirement",
                            "the requirement changed after the approval".into(),
                        ));
                    }
                    match tests.fingerprint(id) {
                        Ok(fingerprint) if fingerprint == stored.values.tests_sha256 => {}
                        Ok(_) => points.push((
                            "approval-tests",
                            "the tests changed after the approval".into(),
                        )),
                        Err(e) => points.push(("approval-tests", format!("cannot read them: {e}"))),
                    }
                    match check_signed(
                        signatures.get(id),
                        &signers,
                        APPROVAL_PURPOSE,
                        &stored.bytes,
                        "approval",
                    ) {
                        Ok(Ok(name)) => approved = Some(name.to_string()),
                        Ok(Err(reason)) => points.push(("approval-signature", reason)),
                        Err(e) => points.push((
                            "approval-signature",
                            format!("cannot read the approval: {e}"),
                        )),
                    }
                }
            }
            // A requirement with a point is no yes, so its approval is named only when it has none.
            let clear = points.is_empty();
            for (word, reason) in points {
                findings.push(Line {
                    id: id.to_string(),
                    text: format!("{word}: {reason}"),
                });
            }
            if let (true, Some(name)) = (clear, approved) {
                yes.push(Line {
                    id: id.to_string(),
                    text: format!("approved by {name}"),
                });
            }
        }
        Answer {
            unclear: Vec::new(),
            findings,
            yes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chips_plugin::{Line, Requirement};
    use chips_tests::{Listing, Test};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// The number of times that [`counting`] has run. Only one test uses it.
    static READS: AtomicUsize = AtomicUsize::new(0);

    /// A finder that counts its reads, and finds no tests.
    fn counting(folder: &Path, ids: &HashSet<&str>) -> Result<Listing, Wrong> {
        READS.fetch_add(1, Ordering::SeqCst);
        no_tests(folder, ids)
    }

    #[test]
    fn the_shared_tests_are_read_one_time_for_all_the_questions() {
        // Two questions ask for the tests of one run: the finder runs once, and both get its answer.
        let folder = test_folder("shared-once");
        let finders: [Finder; 1] = [counting];
        let shared = SharedTests::new(&finders);
        let ids: HashSet<&str> = ["RQ-one-door"].into_iter().collect();
        let before = READS.load(Ordering::SeqCst);
        let first = shared.get(&folder, &ids).ok().unwrap();
        let second = shared.get(&folder, &ids).ok().unwrap();
        assert!(!first.has_test("RQ-one-door") && !second.has_test("RQ-one-door"));
        assert_eq!(READS.load(Ordering::SeqCst) - before, 1);
    }

    #[test]
    fn a_folder_that_cannot_be_listed_is_an_unclear_line_and_never_no_approval() {
        // The folder does not exist, so its listing fails. The question must not say that no one
        // approved the requirement, and it must give a line that starts with the folder's name.
        let folder = test_folder("not-listed").join("no-such-folder");
        let finders: [Finder; 1] = [no_tests];
        let requirements = [requirement("RQ-one-door", &"0".repeat(64))];
        let answer = Approvals {
            tests: &SharedTests::new(&finders),
        }
        .ask(&input(&folder, &requirements));
        assert!(
            answer.findings.is_empty() && answer.yes.is_empty(),
            "{answer:?}"
        );
        assert_eq!(answer.unclear.len(), 1, "{answer:?}");
        assert!(
            answer.unclear[0].starts_with("chips.approvals: cannot read the folder "),
            "{answer:?}"
        );
    }

    /// The fingerprint of `text`, as `sha256sum` prints it.
    fn fp(text: &[u8]) -> String {
        sha256_hex(text).unwrap()
    }

    /// A folder for one test, below the target folder of this build. It is made empty first.
    fn test_folder(name: &str) -> PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/approval-tests");
        let folder = folder.join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// A finder that finds no test, for each requirement of the list.
    fn no_tests(_: &Path, ids: &HashSet<&str>) -> Result<Listing, Wrong> {
        Ok(Listing {
            requirements: ids
                .iter()
                .map(|id| chips_tests::Requirement {
                    id: id.to_string(),
                    tests: Vec::new(),
                })
                .collect(),
            files: BTreeMap::new(),
        })
    }

    /// A finder that refuses `src`, which is a file and not a folder.
    fn refuses_src(_: &Path, _: &HashSet<&str>) -> Result<Listing, Wrong> {
        Err(vec![("src".into(), "src: is not a folder".into())])
    }

    /// A finder that refuses `src` with other words, and a test file.
    fn refuses_src_and_a_test(_: &Path, _: &HashSet<&str>) -> Result<Listing, Wrong> {
        Err(vec![
            ("src".into(), "src: another reason".into()),
            ("tests/a.rs".into(), "tests/a.rs:2: a reason".into()),
        ])
    }

    /// A finder that finds two tests of one requirement in `features/a.feature`, and one test in
    /// `src/b.rs`, which comes after it in the order of the paths.
    fn two_tests_in_one_file(_: &Path, _: &HashSet<&str>) -> Result<Listing, Wrong> {
        let test = |path: &str, line| Test {
            path: path.into(),
            line,
        };
        Ok(Listing {
            requirements: vec![chips_tests::Requirement {
                id: "RQ-one-door".into(),
                tests: vec![
                    test("features/a.feature", 1),
                    test("src/b.rs", 2),
                    test("features/a.feature", 5),
                ],
            }],
            files: BTreeMap::from([
                ("features/a.feature".to_string(), b"A".to_vec()),
                ("src/b.rs".to_string(), b"B".to_vec()),
            ]),
        })
    }

    /// A finder that finds one test in a file whose path has a backslash.
    fn test_with_a_backslash(_: &Path, _: &HashSet<&str>) -> Result<Listing, Wrong> {
        let path = "features/a\\b.feature";
        Ok(Listing {
            requirements: vec![chips_tests::Requirement {
                id: "RQ-one-door".into(),
                tests: vec![Test {
                    path: path.into(),
                    line: 1,
                }],
            }],
            files: BTreeMap::from([(path.to_string(), b"text".to_vec())]),
        })
    }

    /// A finder that must not run. A question with no folder of approvals reads no test.
    fn must_not_run(_: &Path, _: &HashSet<&str>) -> Result<Listing, Wrong> {
        panic!("the tests are read")
    }

    fn requirement(id: &str, sha256: &str) -> Requirement {
        Requirement {
            id: id.into(),
            sha256: sha256.into(),
        }
    }

    fn input<'a>(folder: &'a Path, requirements: &'a [Requirement]) -> Input<'a> {
        Input {
            folder,
            requirements,
            signers: &[],
            today: b"2027-03-01",
        }
    }

    fn line(id: &str, text: &str) -> Line {
        Line {
            id: id.into(),
            text: text.into(),
        }
    }

    #[test]
    fn a_requirement_with_no_test_has_the_fingerprint_of_no_bytes() {
        let tests = Tests {
            files: BTreeMap::new(),
            places: BTreeMap::new(),
        };
        assert_eq!(
            tests.fingerprint("RQ-one-door").unwrap(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn the_list_of_the_tests_has_each_file_once_in_the_order_of_the_paths() {
        // The file `features/a.feature` holds two tests of the requirement. It must be in the list
        // one time, and the list is in the order of the paths, so `src/b.rs` comes after it.
        let finders: [Finder; 1] = [two_tests_in_one_file];
        let ids = HashSet::from(["RQ-one-door"]);
        let tests = read_tests(Path::new("."), &ids, &finders).ok().unwrap();
        // The list is the text that `chips hash-list` writes, one line for each file.
        let list = format!("{}  features/a.feature\n{}  src/b.rs\n", fp(b"A"), fp(b"B"));
        assert_eq!(
            tests.fingerprint("RQ-one-door").unwrap(),
            fp(list.as_bytes())
        );
    }

    #[test]
    fn two_commands_that_refuse_one_path_give_the_line_of_the_first() {
        let finders: [Finder; 2] = [refuses_src, refuses_src_and_a_test];
        let ids = HashSet::from(["RQ-one-door"]);
        let lines = read_tests(Path::new("."), &ids, &finders).err().unwrap();
        assert_eq!(lines, ["src: is not a folder", "tests/a.rs:2: a reason"]);
    }

    #[test]
    fn a_test_file_with_a_backslash_is_refused_when_the_commands_refuse_nothing() {
        let finders: [Finder; 1] = [test_with_a_backslash];
        let ids = HashSet::from(["RQ-one-door"]);
        let lines = read_tests(Path::new("."), &ids, &finders).err().unwrap();
        assert_eq!(
            lines,
            ["features/a\\b.feature: the name has a backslash, and a list cannot hold it"]
        );
    }

    #[test]
    fn without_a_folder_of_approvals_the_question_reads_no_test() {
        let folder = test_folder("no-folder");
        let finders: [Finder; 1] = [must_not_run];
        let requirements = [requirement("RQ-one-door", &"0".repeat(64))];
        let question = Approvals {
            tests: &SharedTests::new(&finders),
        };
        assert_eq!(
            question.ask(&input(&folder, &requirements)),
            Answer::default()
        );
    }

    #[test]
    fn a_requirement_with_no_approval_is_a_finding_and_no_yes() {
        let folder = test_folder("nobody");
        fs::create_dir(folder.join("chips.approvals")).unwrap();
        let finders: [Finder; 1] = [no_tests];
        let requirements = [requirement("RQ-one-door", &"0".repeat(64))];
        let question = Approvals {
            tests: &SharedTests::new(&finders),
        };
        let answer = question.ask(&input(&folder, &requirements));
        assert_eq!(
            answer.findings,
            [line(
                "RQ-one-door",
                "approval: nobody approved this requirement"
            )]
        );
        assert!(answer.yes.is_empty() && answer.unclear.is_empty());
    }

    #[test]
    fn a_changed_requirement_and_changed_tests_without_a_signature_are_three_findings_in_order() {
        let folder = test_folder("three-points");
        let approvals = folder.join("chips.approvals");
        fs::create_dir(&approvals).unwrap();
        let text = format!(
            "approval: 1\nrequirement: RQ-one-door\nrequirement-sha256: {}\ntests-sha256: {}\n",
            "1".repeat(64),
            "2".repeat(64)
        );
        fs::write(approvals.join("RQ-one-door.txt"), text).unwrap();
        let finders: [Finder; 1] = [no_tests];
        let requirements = [requirement("RQ-one-door", &"0".repeat(64))];
        let question = Approvals {
            tests: &SharedTests::new(&finders),
        };
        let answer = question.ask(&input(&folder, &requirements));
        assert_eq!(
            answer.findings,
            [
                line(
                    "RQ-one-door",
                    "approval-requirement: the requirement changed after the approval"
                ),
                line(
                    "RQ-one-door",
                    "approval-tests: the tests changed after the approval"
                ),
                line(
                    "RQ-one-door",
                    "approval-signature: there is no signature next to the approval"
                ),
            ]
        );
        assert!(answer.yes.is_empty());
    }

    #[test]
    fn the_command_prints_the_four_lines_for_the_files_of_today() {
        let folder = test_folder("command");
        let requirements = folder.join("docs/epics/house/requirements");
        fs::create_dir_all(&requirements).unwrap();
        let text = "---\nid: RQ-one-door\ntitle: One door\n---\nThe door opens.\n";
        fs::write(requirements.join("RQ-one-door.md"), text).unwrap();
        let finders: [Finder; 1] = [no_tests];
        let words = [folder.as_os_str().to_owned(), OsString::from("RQ-one-door")];
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = Approval { finders: &finders }
            .run(&words, &mut out, &mut err)
            .unwrap();
        assert_eq!(exit, Exit::Pass);
        let expected = format!(
            "approval: 1\nrequirement: RQ-one-door\nrequirement-sha256: {}\ntests-sha256: {}\n",
            fp(text.as_bytes()),
            fp(b"")
        );
        assert_eq!(String::from_utf8(out).unwrap(), expected);
        assert!(err.is_empty());
    }

    #[test]
    fn an_id_of_another_form_ends_with_2_and_reads_no_file() {
        // The folder holds no docs, so a read of the list would give other lines.
        let folder = test_folder("bad-id");
        let finders: [Finder; 1] = [must_not_run];
        let words = [folder.as_os_str().to_owned(), OsString::from("rq-one")];
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = Approval { finders: &finders }
            .run(&words, &mut out, &mut err)
            .unwrap();
        assert_eq!(exit, Exit::Usage);
        assert!(out.is_empty());
        assert!(String::from_utf8(err).unwrap().starts_with("id: "));
    }
}
