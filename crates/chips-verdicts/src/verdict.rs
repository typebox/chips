//! The verdict of each test. A test passes when each of its parts passes. Else its verdict is the
//! least word of its parts, in the order of the table of the requirement.

use crate::messages::{Report, Scenario};
use std::collections::{BTreeMap, HashMap, HashSet};

/// What happened to a test that did not pass. The words are in the order of the table, so the
/// least word is the first one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Word {
    /// The file with the test is not the file that the tool read.
    Changed,
    /// The tool gave a step the result `FAILED`.
    Failed,
    /// The tool gave a step the result `AMBIGUOUS`.
    Ambiguous,
    /// The tool gave a step the result `UNDEFINED`.
    Undefined,
    /// The tool gave a step the result `PENDING`.
    Pending,
    /// The tool gave a step the result `SKIPPED`.
    Skipped,
    /// A step has no result, or a result that is not on the list, or the report does not say how an
    /// attempt ended.
    Unknown,
    /// The tool did not run the test.
    Missing,
}

impl Word {
    /// The word on the line of a verdict, in small letters.
    pub fn name(self) -> &'static str {
        match self {
            Word::Changed => "changed",
            Word::Failed => "failed",
            Word::Ambiguous => "ambiguous",
            Word::Undefined => "undefined",
            Word::Pending => "pending",
            Word::Skipped => "skipped",
            Word::Unknown => "unknown",
            Word::Missing => "missing",
        }
    }
}

/// The word of a result of a step: `None` for `PASSED`. A result that is not on the list is
/// `unknown`.
pub fn status_word(status: &str) -> Option<Word> {
    match status {
        "PASSED" => None,
        "FAILED" => Some(Word::Failed),
        "AMBIGUOUS" => Some(Word::Ambiguous),
        "UNDEFINED" => Some(Word::Undefined),
        "PENDING" => Some(Word::Pending),
        "SKIPPED" => Some(Word::Skipped),
        _ => Some(Word::Unknown),
    }
}

/// The least of two words, where `None` is no word at all.
pub fn least(a: Option<Word>, b: Option<Word>) -> Option<Word> {
    [a, b].into_iter().flatten().min()
}

/// The verdicts of the tests of one report, with the files that the list read.
pub struct Checked<'a> {
    report: &'a Report,
    /// The word of each file with a test: `None` when its text is the text of today.
    files: HashMap<&'a str, Option<Word>>,
    /// The word of each scenario that was worked out, by its path and its line. A scenario with
    /// many tags is worked out one time.
    cache: HashMap<(String, usize), Option<Word>>,
}

impl<'a> Checked<'a> {
    /// Compares the text of each file with the text in the report. Each file is compared one time,
    /// here, so that a file with many tests is not compared again for each test.
    pub fn new(report: &'a Report, files: &'a BTreeMap<String, Vec<u8>>) -> Self {
        let files = files
            .iter()
            .map(|(path, bytes)| (path.as_str(), file_word(report, path, bytes)))
            .collect();
        Checked {
            report,
            files,
            cache: HashMap::new(),
        }
    }

    /// The word of the test at `line` in the file `path`, or `None` when the test passed.
    pub fn test(&mut self, path: &str, line: usize) -> Option<Word> {
        match self.files.get(path) {
            Some(None) => {}
            Some(Some(word)) => return Some(*word),
            None => return Some(Word::Missing),
        }
        let key = (path.to_string(), line);
        if let Some(word) = self.cache.get(&key) {
            return *word;
        }
        let word = scenario_word(self.report, path, line);
        self.cache.insert(key, word);
        word
    }
}

/// The word of a file: `changed` when the report has another text, and `missing` when it has none.
fn file_word(report: &Report, path: &str, bytes: &[u8]) -> Option<Word> {
    let bytes = bytes.strip_prefix("\u{feff}".as_bytes()).unwrap_or(bytes);
    match report.texts.get(path) {
        None => Some(Word::Missing),
        Some(text) if text.as_bytes() == bytes => None,
        Some(_) => Some(Word::Changed),
    }
}

/// The word of the scenarios at one line of a file: the least word of them all.
fn scenario_word(report: &Report, path: &str, line: usize) -> Option<Word> {
    let Some(scenarios) = report.scenarios.get(&(path.to_string(), line)) else {
        return Some(Word::Missing);
    };
    scenarios.iter().fold(None, |worst, scenario| {
        least(worst, part_word(report, scenario))
    })
}

/// The word of one scenario: the least word of each pickle that names it, and `missing` for each
/// row that has no pickle naming both the scenario and the row.
fn part_word(report: &Report, scenario: &Scenario) -> Option<Word> {
    let pickles = report
        .pickles_naming
        .get(&scenario.id)
        .map(Vec::as_slice)
        .unwrap_or_default();
    if pickles.is_empty() {
        return Some(Word::Missing);
    }
    let named: HashSet<&str> = pickles.iter().map(String::as_str).collect();
    let mut worst = pickles.iter().fold(None, |worst, pickle| {
        least(worst, pickle_word(report, pickle))
    });
    if scenario.examples {
        if scenario.rows.is_empty() {
            worst = least(worst, Some(Word::Missing));
        }
        for row in &scenario.rows {
            let has_pickle = report
                .pickles_naming
                .get(row)
                .is_some_and(|pickles| pickles.iter().any(|p| named.contains(p.as_str())));
            if !has_pickle {
                worst = least(worst, Some(Word::Missing));
            }
        }
    }
    worst
}

/// The word of one pickle: the least word of its testCases.
fn pickle_word(report: &Report, pickle: &str) -> Option<Word> {
    match report.cases_of.get(pickle) {
        None => Some(Word::Missing),
        Some(cases) => cases
            .iter()
            .fold(None, |worst, case| least(worst, case_word(report, case))),
    }
}

/// The word of one testCase: the least word of its attempts that will not be retried.
fn case_word(report: &Report, case: &str) -> Option<Word> {
    let Some(attempts) = report.attempts_of.get(case) else {
        return Some(Word::Missing);
    };
    let Some(plan) = report.plans.get(case) else {
        return Some(Word::Missing);
    };
    // Each step of the plan has one place in an attempt, so the steps of the attempt that are in
    // the plan are counted, and not each step of the plan for each attempt.
    let planned: HashSet<&str> = plan.steps.iter().map(String::as_str).collect();
    let mut worst = None;
    let mut counted = false;
    for id in attempts {
        let Some(attempt) = report.attempts.get(id) else {
            continue;
        };
        if attempt.end == Some(true) {
            continue;
        }
        counted = true;
        if attempt.end.is_none() || !plan.scenario_step {
            worst = least(worst, Some(Word::Unknown));
        }
        let covered = attempt
            .steps
            .iter()
            .filter(|step| planned.contains(step.as_str()))
            .count();
        if covered < planned.len() {
            worst = least(worst, Some(Word::Unknown));
        }
        worst = least(worst, attempt.worst);
    }
    if !counted {
        worst = least(worst, Some(Word::Unknown));
    }
    worst
}
