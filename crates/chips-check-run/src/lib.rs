//! The command `chips check-run <folder> <report>`: compares each receipt of the lock with the
//! verdicts of the report of a test run, and names each point that does not agree. A person runs
//! it before they sign. chips never opens a signature here, so a receipt with a broken signature
//! gets the same answer as a signed one.
//!
//! Each file is opened one time: the requirements by `chips find`, the files of Gherkin by
//! `chips tests`, the report by `chips verdicts`, and the lock by `chips-lock`.

use chips_find::Row;
use chips_lock::{ReceiptValues, Stored, read_lock};
use chips_plugin::{Exit, Plugin, report};
use chips_verdicts::Verdict;
use std::collections::{BTreeMap, HashSet};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips check-run <folder> <report>";

/// The plugin of `chips check-run`.
pub struct CheckRun;

impl Plugin for CheckRun {
    fn name(&self) -> &'static str {
        "check-run"
    }

    fn summary(&self) -> &'static str {
        "Compare each receipt with the report of a test run, and name each point that does not agree"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, file] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        check_run(Path::new(folder), Path::new(file), out, err)
    }
}

/// The lines of one comparison. They are kept apart, so that a no leaves standard output empty.
#[derive(Default)]
struct Lines {
    /// One line for each receipt that agrees.
    agreed: Vec<String>,
    /// One line for each finding.
    findings: Vec<String>,
}

/// Runs the steps of `chips check-run` in their order, and stops at the first one that goes wrong.
/// The verdicts come before the lock, as RQ-check-run-needs-the-verdicts says: a folder or a
/// report with no verdicts says nothing about the lock, so the lock is not read then.
fn check_run(
    folder: &Path,
    file: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    // The list of day 9 comes first. Its rows are kept, so no requirement is read again.
    let rows = match chips_find::find(folder) {
        Ok(rows) => rows,
        Err(lines) => return report(err, &lines),
    };
    let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    // The tests are read from the features only, so no requirement is read a second time.
    let listing = match chips_tests::tests_for(folder, &ids) {
        Ok(listing) => listing,
        Err(wrong) => {
            let lines: Vec<String> = wrong.into_iter().map(|(_, line)| line).collect();
            return report(err, &lines);
        }
    };
    let verdicts = match chips_verdicts::verdicts(&listing, file) {
        Ok(verdicts) => verdicts,
        Err(lines) => return report(err, &lines),
    };
    let lock = read_lock(folder, &ids);
    let problems: Vec<String> = lock.problems.into_iter().map(|(_, line)| line).collect();
    if !problems.is_empty() {
        return report(err, &problems);
    }
    if lock.docs.is_empty() {
        let line = "chips.lock: there is no receipt to compare with the report".to_string();
        return report(err, &[line]);
    }
    let lines = compare(&lock.docs, &rows, &verdicts);
    if lines.findings.is_empty() {
        for line in &lines.agreed {
            writeln!(out, "{line}")?;
        }
        return Ok(Exit::Pass);
    }
    for line in &lines.findings {
        writeln!(err, "{line}")?;
    }
    Ok(Exit::Fail)
}

/// Compares each receipt with the requirement of today and with its verdict. The lines come in the
/// order of the bytes of the ids. A requirement with no receipt has no line, because nobody said
/// `pass` for it.
fn compare(
    receipts: &BTreeMap<String, Stored<ReceiptValues>>,
    rows: &[Row],
    verdicts: &[(String, Verdict)],
) -> Lines {
    // The rows and the verdicts are paired by position, and each pair has the same id. `chips-find`
    // sorts its rows by id, and it refuses two files with one id. `chips-tests` gives one
    // requirement for each id of that list, and sorts them by the bytes of the ids, as `find` does.
    let mut lines = Lines::default();
    for (row, (id, verdict)) in rows.iter().zip(verdicts) {
        let Some(receipt) = receipts.get(id) else {
            continue;
        };
        let before = lines.findings.len();
        // The fingerprint of the requirement is the one that `find` read from the same bytes.
        if receipt.values.requirement_sha256 != row.sha256 {
            lines.findings.push(format!(
                "{id}: requirement: this is not the requirement of the receipt"
            ));
        }
        match verdict {
            Verdict::Untested => lines.findings.push(format!(
                "{id}: test: no scenario has the tag of this requirement, so the report cannot show it"
            )),
            Verdict::Pass => {}
            Verdict::Fail(failures) => {
                for failure in failures {
                    lines.findings.push(format!(
                        "{id}: run: {}:{}  {}",
                        failure.path, failure.line, failure.word
                    ));
                }
            }
        }
        if lines.findings.len() == before {
            lines.agreed.push(format!("{id}  pass"));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use chips_verdicts::Failure;
    use std::path::PathBuf;

    /// A receipt with the fingerprint `sha` of its requirement. Its other values do not matter here.
    fn receipt(sha: &str) -> Stored<ReceiptValues> {
        Stored {
            bytes: Vec::new(),
            values: ReceiptValues {
                requirement_sha256: sha.to_string(),
                build_sha256: String::new(),
                verdict: "pass".to_string(),
                tool: String::new(),
                tool_version: String::new(),
            },
        }
    }

    /// A row of the list with the id `id` and the fingerprint `sha`. Its path does not matter here.
    fn row(id: &str, sha: &str) -> Row {
        Row {
            id: id.to_string(),
            path: format!("docs/{id}.md"),
            sha256: sha.to_string(),
            disk: PathBuf::new(),
        }
    }

    #[test]
    fn a_changed_requirement_comes_before_its_failed_run() {
        // The requirement changed, and a test of it failed: two findings, in the order of the
        // puzzle, and no line that says `pass`.
        let receipts = BTreeMap::from([("RQ-a".to_string(), receipt("old"))]);
        let rows = vec![row("RQ-a", "new")];
        let verdicts = vec![(
            "RQ-a".to_string(),
            Verdict::Fail(vec![Failure {
                path: "features/a.feature".to_string(),
                line: 4,
                word: "skipped",
            }]),
        )];
        let lines = compare(&receipts, &rows, &verdicts);
        assert_eq!(
            lines.findings,
            vec![
                "RQ-a: requirement: this is not the requirement of the receipt",
                "RQ-a: run: features/a.feature:4  skipped",
            ]
        );
        assert!(lines.agreed.is_empty());
    }

    #[test]
    fn a_receipt_that_agrees_gets_a_pass_and_a_requirement_with_no_receipt_gets_nothing() {
        let receipts = BTreeMap::from([("RQ-a".to_string(), receipt("same"))]);
        let rows = vec![row("RQ-a", "same"), row("RQ-b", "other")];
        let verdicts = vec![
            ("RQ-a".to_string(), Verdict::Pass),
            ("RQ-b".to_string(), Verdict::Untested),
        ];
        let lines = compare(&receipts, &rows, &verdicts);
        assert!(lines.findings.is_empty());
        assert_eq!(lines.agreed, vec!["RQ-a  pass"]);
    }

    #[test]
    fn a_requirement_without_a_test_is_a_test_finding() {
        let receipts = BTreeMap::from([("RQ-a".to_string(), receipt("same"))]);
        let rows = vec![row("RQ-a", "same")];
        let verdicts = vec![("RQ-a".to_string(), Verdict::Untested)];
        let lines = compare(&receipts, &rows, &verdicts);
        assert_eq!(
            lines.findings,
            vec![
                "RQ-a: test: no scenario has the tag of this requirement, so the report cannot show it"
            ]
        );
    }
}
