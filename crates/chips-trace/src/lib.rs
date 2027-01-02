//! The traces of day 21. `chips trace <folder> <id> <report>` prints the trace of one requirement: each
//! file with a line that its tests ran, the lines of it, and its fingerprint. `chips check-trace
//! <folder> <trace>` says whether a trace is still current for the files and the tests of today.
//!
//! The report is a coverage report in the form LCOV. A trace is read only in its one form, and each
//! other text is refused with its line. Neither command writes a file, starts a program or asks the
//! clock.

mod coverage;
mod folder;
mod paths;
mod today;
mod trace_file;

pub use folder::{read_folder, read_names};
pub use today::{Difference, Look, Today, compare, unclear_lines};
pub use trace_file::{ReadTrace, TraceFile, number, runs_text};

use chips_approvals::{Tests, read_tests};
use chips_core::{file_bytes, is_id};
use chips_plugin::{Exit, Plugin, report};
use chips_tests::Finder;
use coverage::{Record, read_report};
pub use paths::{Disk, Missing, clear_form};
use paths::{folder_forms, full_rest, is_full, read_counted, slashes};
use std::collections::{BTreeMap, BTreeSet, HashSet, btree_map::Entry};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use trace_file::{ranges, read_trace};

/// The words of the command line of `chips trace`, as the help and the usage show them.
const TRACE_USAGE: &str = "chips trace <folder> <id> <report>";

/// The words of the command line of `chips check-trace`.
const CHECK_USAGE: &str = "chips check-trace <folder> <trace>";

/// The largest report or trace that chips reads, in bytes: 64 MiB.
const LARGEST: usize = 64 << 20;

/// A line that chips refuses, with the number of its line. A refusal with no line number is about
/// the whole file, such as a file that is not UTF-8.
pub(crate) struct Bad {
    /// The number of the wrong line, from 1, or `None` when no line is to blame.
    line: Option<usize>,
    /// What is wrong, in words.
    reason: String,
}

impl Bad {
    /// A refusal of the line `line`.
    pub(crate) fn at(line: usize, reason: impl Into<String>) -> Bad {
        Bad {
            line: Some(line),
            reason: reason.into(),
        }
    }

    /// A refusal of the whole file, with no line number.
    pub(crate) fn whole(reason: impl Into<String>) -> Bad {
        Bad {
            line: None,
            reason: reason.into(),
        }
    }
}

/// The plugin of `chips trace`. It holds the finders of the build, which are the second parts of the
/// commands that find tests.
pub struct Trace<'a> {
    /// The second parts of the commands that find tests, in the order of the build.
    pub finders: &'a [Finder],
}

impl Plugin for Trace<'_> {
    fn name(&self) -> &'static str {
        "trace"
    }

    fn summary(&self) -> &'static str {
        "Print the trace of one requirement: each file and the lines that its tests ran"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {TRACE_USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, id, report_path] = args else {
            writeln!(err, "chips: usage: {TRACE_USAGE}")?;
            return Ok(Exit::Usage);
        };
        // The id is checked before any file is read.
        let Some(id) = id.to_str().filter(|text| is_id(text.as_bytes())) else {
            writeln!(err, "id: the word is not the form of an id")?;
            return Ok(Exit::Usage);
        };
        trace(
            Path::new(folder),
            id,
            Path::new(report_path),
            self.finders,
            out,
            err,
        )
    }
}

/// The plugin of `chips check-trace`. It holds the same finders as `chips trace`.
pub struct CheckTrace<'a> {
    /// The second parts of the commands that find tests, in the order of the build.
    pub finders: &'a [Finder],
}

impl Plugin for CheckTrace<'_> {
    fn name(&self) -> &'static str {
        "check-trace"
    }

    fn summary(&self) -> &'static str {
        "Say whether a trace is current: its tests and its files did not change since the trace was made"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {CHECK_USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, trace_path] = args else {
            writeln!(err, "chips: usage: {CHECK_USAGE}")?;
            return Ok(Exit::Usage);
        };
        check(
            Path::new(folder),
            Path::new(trace_path),
            self.finders,
            out,
            err,
        )
    }
}

/// The line of a refusal, with the path of its file as the command line has it.
fn wrong(shown: &str, bad: &Bad) -> String {
    match bad.line {
        Some(line) => format!("{shown}:{line}: {}", bad.reason),
        None => format!("{shown}: {}", bad.reason),
    }
}

/// Reads a report or a trace as text. A file that cannot be read, is not UTF-8 or is larger than
/// 64 MiB gives its line, which has no line number. `shown` is the path as the command line has it.
fn read_text(path: &Path, shown: &str) -> Result<String, String> {
    let bytes = file_bytes(path, LARGEST).map_err(|e| format!("{shown}: {e}"))?;
    if bytes.len() > LARGEST {
        return Err(format!("{shown}: larger than 64 MiB"));
    }
    String::from_utf8(bytes).map_err(|_| format!("{shown}: not UTF-8"))
}

/// Reads the trace at `path` in its one form, and gives each refusal as its line for standard
/// error. `shown` is the path as the command line has it, and it starts each line.
///
/// # Errors
///
/// The line for standard error: the file cannot be read, or a line of it is not of the form.
pub fn read_trace_file(path: &Path, shown: &str) -> Result<ReadTrace, String> {
    let text = read_text(path, shown)?;
    read_trace(&text).map_err(|bad| wrong(shown, &bad))
}

/// The path of a file, as a report or the command line gives it, as a path in the folder with `/`
/// between its parts. A full path is taken as a path in the folder only when it starts with one of
/// the forms of the folder, which `forms` holds: it is filled the first time that a full path needs
/// it, so one command reads the forms of its folder once.
///
/// # Errors
///
/// The reason, in words, when the full path is not in the folder, or when the path is not of the
/// form of a path in the folder, such as an empty part, a part ending in a dot, or a drive letter.
pub fn file_of(
    folder: &Path,
    path: &str,
    forms: &mut Option<Vec<String>>,
) -> Result<String, &'static str> {
    let path = slashes(path);
    let rel = if is_full(&path) {
        let forms = forms.get_or_insert_with(|| folder_forms(folder));
        full_rest(&path, &forms[..]).ok_or("the full path is not in the folder")?
    } else {
        path
    };
    if !clear_form(&rel) {
        return Err("the path is not in the form of a path in the folder");
    }
    Ok(rel)
}

/// What chips keeps of one file of a trace: its fingerprint, its number of lines, and the lines
/// that ran.
struct FileEntry {
    /// The SHA-256 of the file.
    sha256: String,
    /// The number of its lines.
    count: u64,
    /// The numbers of the lines that ran.
    lines: BTreeSet<u64>,
}

/// `chips trace`: reads the tests of the requirement, then the report, and prints the trace.
fn trace(
    folder: &Path,
    id: &str,
    report_path: &Path,
    finders: &[Finder],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    let rows = match chips_find::find(folder) {
        Ok(rows) => rows,
        Err(lines) => return report(err, &lines),
    };
    if !rows.iter().any(|row| row.id == id) {
        writeln!(
            err,
            "{id}: there is no requirement with this id in the list"
        )?;
        return Ok(Exit::Error);
    }
    let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let tests = match read_tests(folder, &ids, finders) {
        Ok(tests) => tests,
        Err(lines) => return report(err, &lines),
    };
    let shown = report_path.display().to_string();
    let text = match read_text(report_path, &shown) {
        Ok(text) => text,
        Err(line) => return report(err, &[line]),
    };
    let records = match read_report(&text) {
        Ok(records) => records,
        Err(bad) => return report(err, &[wrong(&shown, &bad)]),
    };
    let mut files: BTreeMap<String, FileEntry> = BTreeMap::new();
    let mut disk = Disk::new(folder);
    let mut forms = None;
    let mut any_ran = false;
    for record in &records {
        if record.ran.is_empty() {
            continue;
        }
        any_ran = true;
        if let Err(bad) = add_record(folder, &mut disk, record, &mut forms, &mut files) {
            return report(err, &[wrong(&shown, &bad)]);
        }
    }
    // Each test and each line is a point of its own, so both are said, in this order.
    let mut lines = Vec::new();
    if !tests.has_test(id) {
        lines.push(format!("test: no test has the tag {id}"));
    }
    if !any_ran {
        lines.push("line: no line of the report ran".to_string());
    }
    if !lines.is_empty() {
        for line in &lines {
            writeln!(err, "{line}")?;
        }
        return Ok(Exit::Fail);
    }
    let mut text = format!(
        "trace: 1\nrequirement: {id}\ntests-sha256: {}\n",
        tests.fingerprint(id)?
    );
    for (path, entry) in &files {
        text.push_str(&format!(
            "file: {path}\nfile-sha256: {}\nlines: {}\n",
            entry.sha256,
            ranges(&entry.lines)
        ));
    }
    out.write_all(text.as_bytes())?;
    Ok(Exit::Pass)
}

/// Adds the lines that ran in one record to the files. The file of the record is read the first
/// time, and each of its lines that ran must be a line of the file.
///
/// # Errors
///
/// The refusal of the record, with the line of its `SF`, or of the `DA` of a line that is not in
/// the file.
fn add_record(
    folder: &Path,
    disk: &mut Disk,
    record: &Record,
    forms: &mut Option<Vec<String>>,
    files: &mut BTreeMap<String, FileEntry>,
) -> Result<(), Bad> {
    let rel =
        file_of(folder, &record.path, forms).map_err(|reason| Bad::at(record.line, reason))?;
    let entry = match files.entry(rel.clone()) {
        Entry::Occupied(entry) => entry.into_mut(),
        Entry::Vacant(vacant) => {
            let read = disk
                .locate(&rel)
                .map_err(|missing| match missing {
                    Missing::Unreadable(e) => format!("the file cannot be read: {e}"),
                    other => other.words().to_string(),
                })
                .and_then(|path| {
                    read_counted(&path).map_err(|e| format!("the file cannot be read: {e}"))
                });
            match read {
                Ok((sha256, count)) => vacant.insert(FileEntry {
                    sha256,
                    count,
                    lines: BTreeSet::new(),
                }),
                Err(reason) => return Err(Bad::at(record.line, reason)),
            }
        }
    };
    for ran in &record.ran {
        if ran.number > entry.count {
            return Err(Bad::at(ran.at, "the line is not in the file"));
        }
        entry.lines.insert(ran.number);
    }
    Ok(())
}

/// `chips check-trace`: reads the trace, then compares its requirement, its tests and its files
/// with today. A file that cannot be read is an answer with no result, so it is said first.
fn check(
    folder: &Path,
    trace_path: &Path,
    finders: &[Finder],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    let rows = match chips_find::find(folder) {
        Ok(rows) => rows,
        Err(lines) => return report(err, &lines),
    };
    let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let tests: Tests = match read_tests(folder, &ids, finders) {
        Ok(tests) => tests,
        Err(lines) => return report(err, &lines),
    };
    let shown = trace_path.display().to_string();
    let trace = match read_trace_file(trace_path, &shown) {
        Ok(trace) => trace,
        Err(line) => return report(err, &[line]),
    };
    let listed = rows.iter().any(|row| row.id == trace.requirement);
    let diff = compare(&trace, listed, &tests, &mut Today::new(folder))?;
    if !diff.unclear.is_empty() {
        return report(err, &diff.unclear);
    }
    if diff.lines.is_empty() {
        writeln!(out, "{}  current", trace.requirement)?;
        return Ok(Exit::Pass);
    }
    for line in &diff.lines {
        writeln!(err, "{line}")?;
    }
    Ok(Exit::Fail)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder for one test, below the target folder of this build. It is made empty first.
    fn test_folder(name: &str) -> std::path::PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/trace-tests")
            .join(name);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn forms(list: &[&str]) -> Vec<String> {
        list.iter().map(|text| text.to_string()).collect()
    }

    #[cfg(windows)]
    #[test]
    fn a_full_path_with_the_drive_letter_in_either_case_is_a_path_in_the_folder() {
        // No case can give a full path on Windows, so this test gives one. The folder is given as
        // the system has it, and the same path with the other case of its drive letter is the same
        // file. Both are written with `\`, as a person types them on Windows.
        let folder = test_folder("drive-letter");
        let given = std::path::absolute(&folder).unwrap();
        let given = given.to_str().unwrap();
        let mut chars = given.chars();
        let first = chars.next().unwrap();
        let other = if first.is_ascii_uppercase() {
            first.to_ascii_lowercase()
        } else {
            first.to_ascii_uppercase()
        };
        for drive in [first.to_string(), other.to_string()] {
            let full = format!("{drive}{}\\src\\door.rs", chars.as_str());
            let mut forms = None;
            assert_eq!(
                file_of(&folder, &full, &mut forms).as_deref(),
                Ok("src/door.rs"),
                "{full}"
            );
        }
    }

    #[test]
    fn a_full_path_matches_the_folder_with_a_small_or_a_large_drive_letter() {
        // The folder of the system has a large letter, and the tool writes a small one. The rest is
        // the same whichever letter is used, and whether the slashes are forward or back.
        let folder = forms(&["C:/house"]);
        assert_eq!(
            full_rest("C:/house/src/door.rs", &folder).as_deref(),
            Some("src/door.rs")
        );
        assert_eq!(
            full_rest("c:/house/src/door.rs", &folder).as_deref(),
            Some("src/door.rs")
        );
        let small = forms(&["c:/house"]);
        assert_eq!(
            full_rest("C:/house/src/door.rs", &small).as_deref(),
            Some("src/door.rs")
        );
    }

    #[test]
    fn a_full_path_of_another_folder_or_a_folder_with_another_prefix_is_not_in_it() {
        let folder = forms(&["C:/house"]);
        assert_eq!(full_rest("C:/houses/src/door.rs", &folder), None);
        assert_eq!(full_rest("D:/house/src/door.rs", &folder), None);
        assert_eq!(full_rest("C:/house", &folder), None);
    }

    #[test]
    fn a_unc_folder_matches_its_own_full_path() {
        let folder = forms(&["//host/house"]);
        assert_eq!(
            full_rest("//host/house/src/door.rs", &folder).as_deref(),
            Some("src/door.rs")
        );
        assert_eq!(full_rest("//other/house/src/door.rs", &folder), None);
    }

    #[test]
    fn a_path_in_the_folder_has_no_empty_part_and_no_dot_at_the_end() {
        assert!(clear_form("src/door.rs"));
        assert!(clear_form("a dir/.hidden/é ü.x,y"));
        assert!(clear_form("1:a.rs"));
        assert!(clear_form("src/a:b.rs"));
        assert!(!clear_form(""));
        assert!(!clear_form("src//door.rs"));
        assert!(!clear_form("src/door.rs."));
        assert!(!clear_form("src/door.rs "));
        assert!(!clear_form("src/../door.rs"));
        assert!(!clear_form("c:door.rs"));
        assert!(!clear_form("/src/door.rs"));
        assert!(!clear_form("src\\door.rs"));
        assert!(!clear_form("src/\tdoor.rs"));
    }

    #[test]
    fn a_line_is_counted_with_one_more_when_text_is_after_the_last_line_end() {
        let folder = test_folder("count");
        std::fs::write(folder.join("a.txt"), b"one\ntwo").unwrap();
        std::fs::write(folder.join("b.txt"), b"one\ntwo\n").unwrap();
        std::fs::write(folder.join("c.txt"), b"").unwrap();
        let count = |name: &str| read_counted(&folder.join(name)).unwrap().1;
        assert_eq!(count("a.txt"), 2);
        assert_eq!(count("b.txt"), 2);
        assert_eq!(count("c.txt"), 0);
    }

    #[test]
    fn a_report_takes_the_path_and_the_lines_with_a_count_and_nothing_else() {
        // One U+FEFF before `SF:`, and a `\r` after the path and after `end_of_record`.
        let text =
            "\u{feff}SF:src/a.rs\r\nTN:\nFNDA:1,f\nDA:3,1,text\nDA:4,0\nDA:9,00\nend_of_record\r\n";
        let records = read_report(text).ok().unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].path, "src/a.rs");
        let ran: Vec<u64> = records[0].ran.iter().map(|ran| ran.number).collect();
        assert_eq!(ran, [3]);
    }

    #[test]
    fn a_report_refuses_a_line_zero_and_a_count_with_a_point() {
        assert_eq!(
            read_report("SF:a\nDA:0,1\nend_of_record\n")
                .err()
                .unwrap()
                .line,
            Some(2)
        );
        assert_eq!(
            read_report("SF:a\nDA:1,1.0\nend_of_record\n")
                .err()
                .unwrap()
                .line,
            Some(2)
        );
        assert!(read_report("SF:a\nDA:1,1\n").err().unwrap().line.is_none());
    }

    #[test]
    fn a_trace_has_one_form_and_its_lines_are_in_order_with_gaps() {
        let sha = "a".repeat(64);
        let text = format!(
            "trace: 1\nrequirement: RQ-one-door\ntests-sha256: {sha}\nfile: src/door.rs\nfile-sha256: {sha}\nlines: 4-6 9\n"
        );
        let trace = read_trace(&text).ok().unwrap();
        assert_eq!(trace.requirement, "RQ-one-door");
        assert_eq!(trace.files[0].path, "src/door.rs");
        assert_eq!(trace.files[0].lines, [(4, 6), (9, 9)]);
        for bad in [
            "lines: 4 5",
            "lines: 4-4",
            "lines: 9 4",
            "lines: 4-5 6-7",
            "lines: 04",
            "lines: 4-5 5-7",
        ] {
            let text = format!(
                "trace: 1\nrequirement: RQ-one-door\ntests-sha256: {sha}\nfile: src/door.rs\nfile-sha256: {sha}\n{bad}\n"
            );
            assert_eq!(read_trace(&text).err().unwrap().line, Some(6), "{bad}");
        }
    }

    #[test]
    fn a_trace_with_no_last_line_end_is_wrong_at_its_last_line() {
        let sha = "b".repeat(64);
        let text = format!(
            "trace: 1\nrequirement: RQ-one-door\ntests-sha256: {sha}\nfile: src/door.rs\nfile-sha256: {sha}\nlines: 4"
        );
        assert_eq!(read_trace(&text).err().unwrap().line, Some(6));
    }

    #[test]
    fn a_trace_that_stops_without_a_line_end_is_wrong_at_the_line_that_has_none() {
        assert_eq!(read_trace("trace: 1").err().unwrap().line, Some(1));
        let text = "trace: 1\nrequirement: RQ-one-door";
        assert_eq!(read_trace(text).err().unwrap().line, Some(2));
    }

    #[test]
    fn a_trace_with_two_files_in_the_wrong_order_is_wrong_at_the_second_file() {
        let sha = "c".repeat(64);
        let text = format!(
            "trace: 1\nrequirement: RQ-one-door\ntests-sha256: {sha}\nfile: src/b.rs\nfile-sha256: {sha}\nlines: 1\nfile: src/a.rs\nfile-sha256: {sha}\nlines: 1\n"
        );
        assert_eq!(read_trace(&text).err().unwrap().line, Some(7));
    }

    #[test]
    fn a_report_larger_than_64_mib_or_not_utf_8_has_no_line_number() {
        let folder = test_folder("large");
        let large = folder.join("large.info");
        std::fs::write(&large, vec![b'a'; LARGEST + 1]).unwrap();
        let line = read_text(&large, "large.info").err().unwrap();
        assert!(line.ends_with(": larger than 64 MiB"), "{line}");
        let bad = folder.join("bad.info");
        std::fs::write(&bad, [0xff, b'\n']).unwrap();
        let line = read_text(&bad, "bad.info").err().unwrap();
        assert!(line.ends_with(": not UTF-8"), "{line}");
    }

    #[test]
    fn the_ranges_of_the_lines_are_written_as_the_trace_has_them() {
        let lines: BTreeSet<u64> = [1, 2, 3, 5, 7, 8].into_iter().collect();
        assert_eq!(ranges(&lines), "1-3 5 7-8");
        assert_eq!(ranges(&BTreeSet::new()), "");
    }
}
