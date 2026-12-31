//! Reads a report in Cucumber Messages: one JSON object on each line, with one field for each
//! message. chips keeps the parts of the messages that a verdict needs, and it refuses the report
//! at the first wrong line. Each other field means nothing to chips.

use crate::verdict::{Word, least, status_word};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

/// The largest report that chips reads, in bytes. A larger file is refused.
pub const MAX_REPORT: usize = 64 << 20;

/// What a report says about one attempt of a testCase.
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

/// The plan of one testCase: the steps that it runs, in the order of the report.
#[derive(Default)]
pub struct Plan {
    /// The ids of the steps, with the hooks.
    pub steps: Vec<String>,
    /// Whether one of the steps is a step of the scenario, and not a hook.
    pub scenario_step: bool,
}

/// A scenario of the report, with the ids of its rows when it has examples.
pub struct Scenario {
    /// The id of the scenario.
    pub id: String,
    /// Whether the scenario has examples, in one table or more.
    pub examples: bool,
    /// The ids of the rows of all its tables.
    pub rows: Vec<String>,
}

/// What chips reads from a report that it accepts.
#[derive(Default)]
pub struct Report {
    /// The text of each file of Gherkin, by its uri with `/`, without a U+FEFF at the start.
    pub texts: HashMap<String, String>,
    /// The scenarios of each file, by its uri and its line. Two scenarios can share both.
    pub scenarios: HashMap<(String, usize), Vec<Scenario>>,
    /// The ids of the pickles that name each id in their `astNodeIds`, which is a scenario or a row.
    pub pickles_naming: HashMap<String, Vec<String>>,
    /// The ids of the testCases of each pickle.
    pub cases_of: HashMap<String, Vec<String>>,
    /// The plan of each testCase, by its id.
    pub plans: HashMap<String, Plan>,
    /// The ids of the attempts of each testCase, in the order of the report.
    pub attempts_of: HashMap<String, Vec<String>>,
    /// Each attempt, by its id.
    pub attempts: HashMap<String, Attempt>,
}

/// Why chips refuses a report: the first wrong line, when one is to blame, and the reason.
pub struct Refusal {
    /// The number of the wrong line, from 1, or none when no line is to blame.
    pub line: Option<usize>,
    /// What is wrong, in words.
    pub reason: String,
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
    let none = |reason: &str| Refusal {
        line: None,
        reason: reason.to_string(),
    };
    if bytes.len() > MAX_REPORT {
        return Err(none("the file is larger than 64 MiB"));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| none("the file is not UTF-8"))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut reader = Reader::default();
    for (i, line) in text.split('\n').enumerate() {
        reader.line(line).map_err(|reason| Refusal {
            line: Some(i + 1),
            reason,
        })?;
    }
    reader.finish().map_err(|reason| none(&reason))
}

/// The state while the lines are read. The reader stops at the first wrong line.
#[derive(Default)]
struct Reader {
    report: Report,
    /// The ids that must be unique, each with the kind of message that has it.
    seen: HashSet<(&'static str, String)>,
    /// The number of starts and of ends of the run.
    starts: usize,
    ends: usize,
}

impl Reader {
    /// Reads one line, without its line end.
    fn line(&mut self, text: &str) -> Result<(), String> {
        if text.trim_matches([' ', '\t', '\r']).is_empty() {
            return Ok(());
        }
        let value: Value = serde_json::from_str(text)
            .map_err(|e| format!("the line is not one JSON object: {e}"))?;
        let Value::Object(map) = value else {
            return Err("the line is not an object".to_string());
        };
        for (kind, body) in &map {
            self.message(kind, body)?;
        }
        Ok(())
    }

    /// Reads one message: its kind, and its value.
    fn message(&mut self, kind: &str, body: &Value) -> Result<(), String> {
        match kind {
            "source" => self.source(object(body, "the message source")?),
            "gherkinDocument" => self.document(object(body, "the message gherkinDocument")?),
            "pickle" => self.pickle(object(body, "the message pickle")?),
            "testCase" => self.case(object(body, "the message testCase")?),
            "testCaseStarted" => self.started(object(body, "the message testCaseStarted")?),
            "testStepFinished" => self.step_finished(object(body, "the message testStepFinished")?),
            "testCaseFinished" => self.case_finished(object(body, "the message testCaseFinished")?),
            "testRunStarted" => {
                object(body, "the message testRunStarted")?;
                self.starts += 1;
                if self.starts > 1 {
                    return Err("a second start of the run".to_string());
                }
                Ok(())
            }
            "testRunFinished" => {
                object(body, "the message testRunFinished")?;
                self.ends += 1;
                if self.ends > 1 {
                    return Err("a second end of the run".to_string());
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn source(&mut self, m: &Map<String, Value>) -> Result<(), String> {
        let uri = norm(text(m, "uri")?);
        let data = text(m, "data")?;
        if !self.seen.insert(("source", uri.clone())) {
            return Err(format!("a second text of the file {uri}"));
        }
        let data = data.strip_prefix('\u{feff}').unwrap_or(data);
        self.report.texts.insert(uri, data.to_string());
        Ok(())
    }

    fn document(&mut self, m: &Map<String, Value>) -> Result<(), String> {
        let uri = norm(text(m, "uri")?);
        if !self.seen.insert(("document", uri.clone())) {
            return Err(format!("a second document of the file {uri}"));
        }
        if let Some(feature) = object_or_none(m, "feature")? {
            self.children(&uri, list(feature, "children")?)?;
        }
        Ok(())
    }

    /// Reads the children of a feature or of a rule. A rule has children of its own, so this calls
    /// itself for them. The nesting is limited by serde_json, so the stack is safe.
    fn children(&mut self, uri: &str, children: &[Value]) -> Result<(), String> {
        for child in children {
            let child = object(child, "an item of the field children")?;
            if let Some(scenario) = object_or_none(child, "scenario")? {
                self.scenario(uri, scenario)?;
            }
            if let Some(rule) = object_or_none(child, "rule")? {
                self.children(uri, list(rule, "children")?)?;
            }
        }
        Ok(())
    }

    fn scenario(&mut self, uri: &str, m: &Map<String, Value>) -> Result<(), String> {
        let id = text(m, "id")?;
        if !self.seen.insert(("scenario", id.to_string())) {
            return Err(format!("a second scenario with the id {id}"));
        }
        let location =
            object_or_none(m, "location")?.ok_or("the scenario has no field location")?;
        let line = line_number(location.get("line"))?;
        let tables = list(m, "examples")?;
        let mut rows = Vec::new();
        for table in tables {
            let table = object(table, "an item of the field examples")?;
            for row in list(table, "tableBody")? {
                let row_id = text(object(row, "an item of the field tableBody")?, "id")?;
                if !self.seen.insert(("row", row_id.to_string())) {
                    return Err(format!("a second row with the id {row_id}"));
                }
                rows.push(row_id.to_string());
            }
        }
        if let Some(line) = line {
            let scenario = Scenario {
                id: id.to_string(),
                examples: !tables.is_empty(),
                rows,
            };
            self.report
                .scenarios
                .entry((uri.to_string(), line))
                .or_default()
                .push(scenario);
        }
        Ok(())
    }

    fn pickle(&mut self, m: &Map<String, Value>) -> Result<(), String> {
        let id = text(m, "id")?;
        if !self.seen.insert(("pickle", id.to_string())) {
            return Err(format!("a second pickle with the id {id}"));
        }
        let Some(Value::Array(ast)) = m.get("astNodeIds") else {
            return Err("the field astNodeIds is missing or is not a list".to_string());
        };
        let mut named = HashSet::new();
        for item in ast {
            let name = item
                .as_str()
                .ok_or("an item of the field astNodeIds is not text")?;
            // A name that comes twice in one pickle names it once.
            if named.insert(name) {
                self.report
                    .pickles_naming
                    .entry(name.to_string())
                    .or_default()
                    .push(id.to_string());
            }
        }
        Ok(())
    }

    fn case(&mut self, m: &Map<String, Value>) -> Result<(), String> {
        let id = text(m, "id")?;
        if !self.seen.insert(("testCase", id.to_string())) {
            return Err(format!("a second testCase with the id {id}"));
        }
        let pickle = text(m, "pickleId")?;
        let mut plan = Plan::default();
        for step in list(m, "testSteps")? {
            let step = object(step, "an item of the field testSteps")?;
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

    fn started(&mut self, m: &Map<String, Value>) -> Result<(), String> {
        let id = text(m, "id")?;
        let case = text(m, "testCaseId")?;
        let attempt = self.report.attempts.entry(id.to_string()).or_default();
        if attempt.started {
            return Err(format!("a second start of the attempt {id}"));
        }
        attempt.started = true;
        self.report
            .attempts_of
            .entry(case.to_string())
            .or_default()
            .push(id.to_string());
        Ok(())
    }

    fn step_finished(&mut self, m: &Map<String, Value>) -> Result<(), String> {
        let attempt = text(m, "testCaseStartedId")?;
        let step = text(m, "testStepId")?;
        let result = object(
            m.get("testStepResult")
                .ok_or("the field testStepResult is missing")?,
            "the field testStepResult",
        )?;
        let word = status_word(text(result, "status")?);
        let attempt = self.report.attempts.entry(attempt.to_string()).or_default();
        attempt.steps.insert(step.to_string());
        attempt.worst = least(attempt.worst, word);
        Ok(())
    }

    fn case_finished(&mut self, m: &Map<String, Value>) -> Result<(), String> {
        let attempt = text(m, "testCaseStartedId")?;
        let retried = m
            .get("willBeRetried")
            .and_then(Value::as_bool)
            .ok_or("the field willBeRetried is missing or is not true or false")?;
        let attempt = self.report.attempts.entry(attempt.to_string()).or_default();
        if attempt.end.is_some() {
            return Err("a second end of an attempt".to_string());
        }
        attempt.end = Some(retried);
        Ok(())
    }

    fn finish(self) -> Result<Report, String> {
        if self.starts == 0 {
            return Err("there is no start of the run".to_string());
        }
        if self.ends == 0 {
            return Err("there is no end of the run".to_string());
        }
        Ok(self.report)
    }
}

/// The uri as chips reads it: a `\` is a `/`.
fn norm(uri: &str) -> String {
    uri.replace('\\', "/")
}

/// The object `v`, which is named `name` in the message of a refusal.
fn object<'a>(v: &'a Value, name: &str) -> Result<&'a Map<String, Value>, String> {
    v.as_object()
        .ok_or_else(|| format!("{name} is not an object"))
}

/// The object in the field `key`. A field that is left out has none, and any other value that is
/// not an object is wrong.
fn object_or_none<'a>(
    m: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<&'a Map<String, Value>>, String> {
    match m.get(key) {
        None => Ok(None),
        Some(v) => object(v, &format!("the field {key}")).map(Some),
    }
}

/// The list in the field `key`. A field that is left out is an empty list, and any other value
/// that is not a list is wrong.
fn list<'a>(m: &'a Map<String, Value>, key: &str) -> Result<&'a [Value], String> {
    match m.get(key) {
        None => Ok(&[]),
        Some(Value::Array(items)) => Ok(items),
        Some(_) => Err(format!("the field {key} is not a list")),
    }
}

/// The text in the field `key`, which must be there.
fn text<'a>(m: &'a Map<String, Value>, key: &str) -> Result<&'a str, String> {
    m.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("the field {key} is missing or is not text"))
}

/// The number of the line of a scenario: a whole number from 1, with digits only. A number of 2^64
/// or more is a whole number too, and no test has that line, so it gives none. A number with a
/// point, such as `9.0`, is wrong.
fn line_number(v: Option<&Value>) -> Result<Option<usize>, String> {
    let n = match v {
        Some(Value::Number(n)) => n,
        Some(_) => return Err("the field line of the location is not a number".to_string()),
        None => return Err("the field line of the location is missing".to_string()),
    };
    if let Some(x) = n.as_u64() {
        return if x >= 1 {
            Ok(usize::try_from(x).ok())
        } else {
            Err("the field line of the location is 0".to_string())
        };
    }
    match n.as_f64() {
        Some(f) if f.fract() == 0.0 && f >= 18_446_744_073_709_551_616.0 => Ok(None),
        _ => Err("the field line of the location is not a whole number from 1".to_string()),
    }
}
