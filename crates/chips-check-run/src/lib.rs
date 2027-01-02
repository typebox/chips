//! The command `chips check-run <folder> <report>`: compares each receipt of the lock with the
//! verdicts of the report of a test run, and names each point that does not agree. A person runs
//! it before they sign. chips never opens a signature here, so a receipt with a broken signature
//! gets the same answer as a signed one.
//!
//! Each file is opened one time: the requirements by `chips find`, the files of Gherkin by
//! `chips tests`, the report by `chips verdicts`, and the lock by `chips save`'s reader.

use chips_lock::{ReceiptValues, Stored, read_lock};
use chips_plugin::{Exit, Plugin, report};
use chips_verdicts::Verdict;
use std::collections::{BTreeMap, HashMap, HashSet};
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
/// The verdicts come before the lock, as the puzzle orders them, so each step reads only what the
/// earlier ones have read.
fn check_run(
    folder: &Path,
    file: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    // The list of day 9 comes first, and its fingerprints are kept, so no requirement is read again.
    let rows = match chips_find::find(folder) {
        Ok(rows) => rows,
        Err(lines) => return report(err, &lines),
    };
    let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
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
    let fingerprints: HashMap<&str, &str> = rows
        .iter()
        .map(|row| (row.id.as_str(), row.sha256.as_str()))
        .collect();
    let lines = compare(&lock.docs, &fingerprints, &verdicts)?;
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

/// Compares each receipt with the requirement of today and with its verdict. The receipts and the
/// verdicts are both in the order of the bytes of the ids, so the lines come in that order too.
/// A requirement with no receipt has no line, because nobody said `pass` for it.
///
/// # Errors
///
/// A receipt with no requirement in the list. The lock reader refuses such a file, so this is not
/// reached in practice.
fn compare(
    receipts: &BTreeMap<String, Stored<ReceiptValues>>,
    fingerprints: &HashMap<&str, &str>,
    verdicts: &[(String, Verdict)],
) -> io::Result<Lines> {
    let mut lines = Lines::default();
    for (id, verdict) in verdicts {
        let Some(receipt) = receipts.get(id) else {
            continue;
        };
        let before = lines.findings.len();
        // The fingerprint of the requirement is the one that `find` read from the same bytes.
        let today = *fingerprints
            .get(id.as_str())
            .ok_or_else(|| io::Error::other("a receipt has no requirement in the list"))?;
        if receipt.values.requirement_sha256 != today {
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
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chips_verdicts::Failure;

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

    #[test]
    fn a_changed_requirement_comes_before_its_failed_run() {
        // The requirement changed, and a test of it failed: two findings, in the order of the
        // puzzle, and no line that says `pass`.
        let receipts = BTreeMap::from([("RQ-a".to_string(), receipt("old"))]);
        let fingerprints = HashMap::from([("RQ-a", "new")]);
        let verdicts = vec![(
            "RQ-a".to_string(),
            Verdict::Fail(vec![Failure {
                path: "features/a.feature".to_string(),
                line: 4,
                word: "skipped",
            }]),
        )];
        let lines = compare(&receipts, &fingerprints, &verdicts).unwrap();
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
        let fingerprints = HashMap::from([("RQ-a", "same"), ("RQ-b", "other")]);
        let verdicts = vec![
            ("RQ-a".to_string(), Verdict::Pass),
            ("RQ-b".to_string(), Verdict::Untested),
        ];
        let lines = compare(&receipts, &fingerprints, &verdicts).unwrap();
        assert!(lines.findings.is_empty());
        assert_eq!(lines.agreed, vec!["RQ-a  pass"]);
    }

    #[test]
    fn a_requirement_without_a_test_is_a_test_finding() {
        let receipts = BTreeMap::from([("RQ-a".to_string(), receipt("same"))]);
        let fingerprints = HashMap::from([("RQ-a", "same")]);
        let verdicts = vec![("RQ-a".to_string(), Verdict::Untested)];
        let lines = compare(&receipts, &fingerprints, &verdicts).unwrap();
        assert_eq!(
            lines.findings,
            vec![
                "RQ-a: test: no scenario has the tag of this requirement, so the report cannot show it"
            ]
        );
    }
}
