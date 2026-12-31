//! Reads a report in Cucumber Messages: one JSON object on each line, with one field for each
//! message. chips keeps the parts of the messages that a verdict needs, and it refuses the report
//! when one of those parts is wrong. Each other field means nothing to chips.

use crate::verdict::{Word, least, status_word};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

/// The largest report that chips reads, in bytes. A larger file is refused.
pub const MAX_REPORT: usize = 64 << 20;

/// What a report says about one attempt of a test case.
#[derive(Default)]
pub struct Attempt {
    /// Whether the report has a start of the attempt.
    pub started: bool,
    /// Whether the attempt has an end, and whether the report says that it will be retried.
    pub end: Option<bool>,
    /// The ids of the steps that have a result in this attempt, with or without a place in a plan.
    pub steps: HashSet<String>,
    /// The least word of the results of this attempt. It is none when each result is `PASSED`.
    pub worst: Option<Word>,
}

/// The plan of one test case: the steps that it runs, in the order of the report.
#[derive(Default)]
pub struct Plan {
    /// The ids of the steps, with the hooks.
    pub steps: Vec<String>,
    /// Whether one of the steps is a step of the scenario, and not a hook.
    pub scenario_step: bool,
}

/// What chips reads from a report that it accepts.
#[derive(Default)]
pub struct Report {
    /// The text of each file of Gherkin, by its uri with `/`, without a U+FEFF at the start.
    pub texts: HashMap<String, String>,
    /// The parts of each scenario, by its uri and its line. A part is the list of ids of its
    /// pickle: the id of the scenario, and then the id of the row when it has one.
    pub scenarios: HashMap<(String, usize), Vec<Vec<String>>>,
    /// The ids of the pickles, by their `astNodeIds`.
    pub pickles: HashMap<Vec<String>, Vec<String>>,
    /// The ids of the test cases, by the id of their pickle.
    pub cases_of: HashMap<String, Vec<String>>,
    /// The plan of each test case, by its id.
    pub plans: HashMap<String, Plan>,
    /// The ids of the attempts, by the id of their test case, in the order of the report.
    pub attempts_of: HashMap<String, Vec<String>>,
    /// Each attempt, by its id.
    pub attempts: HashMap<String, Attempt>,
}

/// Why chips refuses a report. The line is the first wrong line, when one is to blame.
pub struct Refusal {
    /// The number of the wrong line, from 1, or none when no line is to blame.
    pub line: Option<usize>,
    /// What is wrong, in words.
    pub reason: &'static str,
}

impl Refusal {
    /// The line for standard error: `<shown>:<line>: <reason>`, or `<shown>: <reason>` when no line
    /// is to blame. `shown` is the name of the report, as it is on the command line.
    pub fn message(&self, shown: &str) -> String {
        match self.line {
            Some(line) => format!("{shown}:{line}: {}", self.reason),
            None => format!("{shown}: {}", self.reason),
        }
    }
}

/// Reads a report. It returns the parts of the report that a verdict needs, or the first wrong line.
///
/// # Errors
///
/// The refusal of the report: a report that is too large or not UTF-8, the first wrong line, or a
/// report with no start or no end of the run.
pub fn read(bytes: &[u8]) -> Result<Report, Refusal> {
    let none = |reason| Refusal { line: None, reason };
    if bytes.len() > MAX_REPORT {
        return Err(none("the file is larger than 64 MiB"));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| none("the file is not UTF-8"))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut reader = Reader::default();
    for (i, line) in text.split('\n').enumerate() {
        reader.line(i + 1, line);
    }
    reader.finish()
}

/// The state while the lines are read. The lines come in order, so the first refusal is the first
/// wrong line.
#[derive(Default)]
struct Reader {
    report: Report,
    /// The ids that must be unique, each with the kind of message that has it.
    seen: HashSet<(&'static str, String)>,
    /// The number of starts and of ends of the run.
    starts: usize,
    ends: usize,
    /// The first wrong line, with its reason.
    wrong: Option<(usize, &'static str)>,
}

impl Reader {
    /// Reads one line, without its line end.
    fn line(&mut self, n: usize, text: &str) {
        if text.trim_matches([' ', '\t', '\r']).is_empty() {
            return;
        }
        let Ok(value) = serde_json::from_str::<Value>(text) else {
            return self.refuse(n, "the line is not one JSON object");
        };
        let Value::Object(map) = value else {
            return self.refuse(n, "the line is not an object");
        };
        for (kind, body) in &map {
            if let Err(reason) = self.message(kind, body) {
                self.refuse(n, reason);
            }
        }
    }

    fn refuse(&mut self, n: usize, reason: &'static str) {
        self.wrong.get_or_insert((n, reason));
    }

    /// Reads one message: its kind and its value.
    fn message(&mut self, kind: &str, body: &Value) -> Result<(), &'static str> {
        match kind {
            "source" => self.source(object(body)?),
            "gherkinDocument" => self.document(object(body)?),
            "pickle" => self.pickle(object(body)?),
            "testCase" => self.case(object(body)?),
            "testCaseStarted" => self.started(object(body)?),
            "testStepFinished" => self.step_finished(object(body)?),
            "testCaseFinished" => self.case_finished(object(body)?),
            "testRunStarted" => {
                object(body)?;
                self.starts += 1;
                if self.starts > 1 {
                    return Err("a second start of the run");
                }
                Ok(())
            }
            "testRunFinished" => {
                object(body)?;
                self.ends += 1;
                if self.ends > 1 {
                    return Err("a second end of the run");
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn source(&mut self, m: &Map<String, Value>) -> Result<(), &'static str> {
        let uri = norm(text(m, "uri")?);
        let data = text(m, "data")?;
        if !self.seen.insert(("source", uri.clone())) {
            return Err("a second text of this file");
        }
        let data = data.strip_prefix('\u{feff}').unwrap_or(data);
        self.report.texts.insert(uri, data.to_string());
        Ok(())
    }

    fn document(&mut self, m: &Map<String, Value>) -> Result<(), &'static str> {
        let uri = norm(text(m, "uri")?);
        if !self.seen.insert(("document", uri.clone())) {
            return Err("a second document of this file");
        }
        if let Some(feature) = object_or_none(m, "feature")? {
            for child in list(feature, "children")? {
                let child = object(child)?;
                if let Some(scenario) = object_or_none(child, "scenario")? {
                    self.scenario(&uri, scenario)?;
                }
                if let Some(rule) = object_or_none(child, "rule")? {
                    for child in list(rule, "children")? {
                        let child = object(child)?;
                        if let Some(scenario) = object_or_none(child, "scenario")? {
                            self.scenario(&uri, scenario)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn scenario(&mut self, uri: &str, m: &Map<String, Value>) -> Result<(), &'static str> {
        let id = text(m, "id")?;
        if !self.seen.insert(("scenario", id.to_string())) {
            return Err("a second scenario with this id");
        }
        let location = object_or_none(m, "location")?.ok_or("the scenario has no location")?;
        let line = location
            .get("line")
            .and_then(Value::as_u64)
            .filter(|n| *n >= 1)
            .ok_or("the line of a scenario is not a whole number from 1")?;
        let mut parts = Vec::new();
        let tables = list(m, "examples")?;
        if tables.is_empty() {
            parts.push(vec![id.to_string()]);
        }
        for table in tables {
            for row in list(object(table)?, "tableBody")? {
                let row_id = text(object(row)?, "id")?;
                if !self.seen.insert(("row", row_id.to_string())) {
                    return Err("a second row with this id");
                }
                parts.push(vec![id.to_string(), row_id.to_string()]);
            }
        }
        if let Ok(line) = usize::try_from(line) {
            self.report
                .scenarios
                .entry((uri.to_string(), line))
                .or_insert(parts);
        }
        Ok(())
    }

    fn pickle(&mut self, m: &Map<String, Value>) -> Result<(), &'static str> {
        let id = text(m, "id")?;
        if !self.seen.insert(("pickle", id.to_string())) {
            return Err("a second pickle with this id");
        }
        let ast = m
            .get("astNodeIds")
            .and_then(Value::as_array)
            .ok_or("astNodeIds is not a list")?;
        let ids = ast
            .iter()
            .map(|v| v.as_str().map(str::to_string))
            .collect::<Option<Vec<String>>>()
            .ok_or("an item of astNodeIds is not text")?;
        self.report
            .pickles
            .entry(ids)
            .or_default()
            .push(id.to_string());
        Ok(())
    }

    fn case(&mut self, m: &Map<String, Value>) -> Result<(), &'static str> {
        let id = text(m, "id")?;
        let pickle = text(m, "pickleId")?;
        if !self.seen.insert(("case", id.to_string())) {
            return Err("a second test case with this id");
        }
        let mut plan = Plan::default();
        for step in list(m, "testSteps")? {
            let step = object(step)?;
            plan.steps.push(text(step, "id")?.to_string());
            if step.get("pickleStepId").is_some() {
                text(step, "pickleStepId")?;
                plan.scenario_step = true;
            }
        }
        self.report
            .cases_of
            .entry(pickle.to_string())
            .or_default()
            .push(id.to_string());
        self.report.plans.insert(id.to_string(), plan);
        Ok(())
    }

    fn started(&mut self, m: &Map<String, Value>) -> Result<(), &'static str> {
        let id = text(m, "id")?;
        let case = text(m, "testCaseId")?;
        let attempt = self.report.attempts.entry(id.to_string()).or_default();
        if attempt.started {
            return Err("a second start of this attempt");
        }
        attempt.started = true;
        self.report
            .attempts_of
            .entry(case.to_string())
            .or_default()
            .push(id.to_string());
        Ok(())
    }

    fn step_finished(&mut self, m: &Map<String, Value>) -> Result<(), &'static str> {
        let attempt = text(m, "testCaseStartedId")?;
        let step = text(m, "testStepId")?;
        let result = object(
            m.get("testStepResult")
                .ok_or("the result of a step is missing")?,
        )?;
        let word = status_word(text(result, "status")?);
        let attempt = self.report.attempts.entry(attempt.to_string()).or_default();
        attempt.steps.insert(step.to_string());
        attempt.worst = least(attempt.worst, word);
        Ok(())
    }

    fn case_finished(&mut self, m: &Map<String, Value>) -> Result<(), &'static str> {
        let attempt = text(m, "testCaseStartedId")?;
        let retried = m
            .get("willBeRetried")
            .and_then(Value::as_bool)
            .ok_or("willBeRetried is not true or false")?;
        let attempt = self.report.attempts.entry(attempt.to_string()).or_default();
        if attempt.end.is_some() {
            return Err("a second end of this attempt");
        }
        attempt.end = Some(retried);
        Ok(())
    }

    fn finish(self) -> Result<Report, Refusal> {
        if let Some((line, reason)) = self.wrong {
            return Err(Refusal {
                line: Some(line),
                reason,
            });
        }
        let none = |reason| Refusal { line: None, reason };
        if self.starts == 0 {
            return Err(none("there is no start of the run"));
        }
        if self.ends == 0 {
            return Err(none("there is no end of the run"));
        }
        Ok(self.report)
    }
}

/// The uri as chips reads it: a `\` is a `/`.
fn norm(uri: &str) -> String {
    uri.replace('\\', "/")
}

/// The value of a message or of a field, when it is an object.
fn object(v: &Value) -> Result<&Map<String, Value>, &'static str> {
    v.as_object().ok_or("a message or a field is not an object")
}

/// The object in the field `key`. A field that is left out gives none, and any other value that is
/// not an object is wrong.
fn object_or_none<'a>(
    m: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<&'a Map<String, Value>>, &'static str> {
    match m.get(key) {
        None => Ok(None),
        Some(v) => object(v).map(Some),
    }
}

/// The list in the field `key`. A field that is left out is an empty list, and any other value that
/// is not a list is wrong.
fn list<'a>(m: &'a Map<String, Value>, key: &str) -> Result<&'a [Value], &'static str> {
    match m.get(key) {
        None => Ok(&[]),
        Some(Value::Array(items)) => Ok(items),
        Some(_) => Err("a list is not a list"),
    }
}

/// The text in the field `key`, which must be there.
fn text<'a>(m: &'a Map<String, Value>, key: &str) -> Result<&'a str, &'static str> {
    m.get(key)
        .and_then(Value::as_str)
        .ok_or("a field that must be there has no text")
}
