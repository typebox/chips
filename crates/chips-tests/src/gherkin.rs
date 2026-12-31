//! Reads a file of Gherkin as far as chips needs it: the line of each scenario, and the ids of the
//! requirements that its tags name. chips knows the English keywords only. Where a line is not
//! clear, chips refuses the file and names the first wrong line.

use chips_core::Refusal;
use std::collections::{BTreeSet, HashSet};

/// Where the reader is in the file.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ctx {
    /// Before the feature. Only comments, tags and the feature line are allowed.
    Before,
    /// In the description of the feature or of a rule. Its lines are text.
    Desc,
    /// In a background. Its steps are steps.
    Background,
    /// In a scenario. Its steps are steps, and `Examples:` starts a table.
    Scenario,
    /// After `Examples:`. Its table and the lines after it are text.
    Examples,
}

/// What a line starts with, when it has a keyword of Gherkin.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Feature,
    Rule,
    Background,
    Scenario,
    Examples,
    Step,
    Text,
}

/// The line that takes the tags before it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Feature,
    Rule,
    Scenario,
    Examples,
    /// Any other line. The tags before it are refused.
    Other,
}

/// The tags that wait for the next line that means something.
struct Group {
    /// The line of the first tag line.
    start: usize,
    /// Each tag with its line, and without its `@`.
    tags: Vec<(usize, String)>,
}

/// The state of the reader of one file.
struct Reader<'a> {
    /// The ids of the requirements of the list.
    ids: &'a HashSet<&'a str>,
    ctx: Ctx,
    /// The ids on the tags of the feature. Each id is kept once, however often a tag repeats it.
    feature_ids: BTreeSet<String>,
    /// The ids on the tags of the rule that is open. Each id is kept once.
    rule_ids: BTreeSet<String>,
    /// Whether a scenario has come since the feature or the rule.
    scenario_seen: bool,
    group: Option<Group>,
    /// Whether the last line that means something is a step.
    last_step: bool,
    /// The line that opened a doc string, and its mark: `"""` or three backquotes.
    doc: Option<(usize, &'static str)>,
    /// Each wrong line, with its reason.
    errors: Vec<(usize, &'static str)>,
    /// The line of each scenario with the id of a tag that names it. Each pair is kept once.
    found: BTreeSet<(usize, String)>,
}

/// The scenarios of one file of Gherkin: the line of each scenario, with each id that its tags
/// name. `text` is the file, and `ids` are the ids of the requirements of the list.
///
/// # Errors
///
/// The first wrong line of the file, when chips refuses it.
pub fn scenarios(text: &str, ids: &HashSet<&str>) -> Result<BTreeSet<(usize, String)>, Refusal> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut reader = Reader::new(ids);
    let parts: Vec<&str> = text.split('\n').collect();
    let last = parts.len() - 1;
    for (i, &part) in parts.iter().enumerate() {
        // A line end is `\n` or `\r\n`. The last part has no line end.
        let line = if i < last {
            part.strip_suffix('\r').unwrap_or(part)
        } else {
            part
        };
        if line.contains('\r') {
            reader.error(i + 1, "a carriage return is not part of a line end");
        }
        reader.line(i + 1, line);
    }
    reader.finish()
}

impl<'a> Reader<'a> {
    fn new(ids: &'a HashSet<&'a str>) -> Self {
        Reader {
            ids,
            ctx: Ctx::Before,
            feature_ids: BTreeSet::new(),
            rule_ids: BTreeSet::new(),
            scenario_seen: false,
            group: None,
            last_step: false,
            doc: None,
            errors: Vec::new(),
            found: BTreeSet::new(),
        }
    }

    fn error(&mut self, line: usize, reason: &'static str) {
        self.errors.push((line, reason));
    }

    /// Reads one line, without its line end.
    fn line(&mut self, n: usize, raw: &str) {
        if let Some((_, mark)) = self.doc {
            // In a doc string each line is text, up to the line that starts with the mark.
            if raw.trim_start().starts_with(mark) {
                self.doc = None;
                self.last_step = false;
            }
            return;
        }
        let t = raw.trim_start();
        if t.starts_with('#') {
            if self.ctx == Ctx::Before && language_word(t).is_some_and(|word| word != "en") {
                self.error(n, "the language of the feature is not en");
            }
            return;
        }
        if t.is_empty() {
            return;
        }
        if t.starts_with('@') {
            self.tag_line(n, t);
            self.last_step = false;
            return;
        }
        let target = self.target(t);
        let own = self.close_group(target);
        self.significant(n, t, own);
    }

    /// Reads a line with tags, and adds its tags to the group that waits for the next line.
    fn tag_line(&mut self, n: usize, t: &str) {
        let mut tags = Vec::new();
        for part in cut_comment(t).split('@').skip(1) {
            let name = part.trim_end_matches(&[' ', '\t'][..]);
            if name.is_empty() {
                continue;
            }
            if name.chars().any(char::is_whitespace) {
                self.error(n, "a tag has whitespace in it");
                continue;
            }
            if is_rq(name) && !self.ids.contains(name) {
                self.error(
                    n,
                    "a tag that starts with @RQ- is not the id of a requirement in the list",
                );
            }
            tags.push((n, name.to_string()));
        }
        let group = self.group.get_or_insert_with(|| Group {
            start: n,
            tags: Vec::new(),
        });
        group.tags.extend(tags);
    }

    /// The line that the tags before `t` would name.
    fn target(&self, t: &str) -> Target {
        match (kind(t), self.ctx) {
            (Kind::Feature, Ctx::Before) => Target::Feature,
            (Kind::Rule, c) if c != Ctx::Before => Target::Rule,
            (Kind::Scenario, c) if c != Ctx::Before => Target::Scenario,
            (Kind::Examples, Ctx::Scenario | Ctx::Examples) => Target::Examples,
            _ => Target::Other,
        }
    }

    /// Ends the group of tags, if there is one, at a line with `target`. It refuses the group when
    /// the line does not take its tags. It returns the valid ids of the group.
    fn close_group(&mut self, target: Target) -> BTreeSet<String> {
        let Some(group) = self.group.take() else {
            return BTreeSet::new();
        };
        let mut ids = BTreeSet::new();
        let mut first_rq = None;
        for (line, name) in &group.tags {
            if is_rq(name) {
                first_rq.get_or_insert(*line);
                if self.ids.contains(name.as_str()) {
                    ids.insert(name.clone());
                }
            }
        }
        match target {
            Target::Other => self.error(
                group.start,
                "the tags are not before a feature, a rule, a scenario or examples in its place",
            ),
            Target::Examples => {
                if let Some(line) = first_rq {
                    self.error(line, "a tag that starts with @RQ- is not for examples");
                }
            }
            Target::Feature | Target::Rule | Target::Scenario => {}
        }
        ids
    }

    /// Reads a line that is not empty, not a comment and not a tag. `own` are the valid ids of the
    /// tags before it.
    fn significant(&mut self, n: usize, t: &str, own: BTreeSet<String>) {
        if self.last_step && (t.starts_with("\"\"\"") || t.starts_with("```")) {
            let mark = if t.starts_with("\"\"\"") {
                "\"\"\""
            } else {
                "```"
            };
            self.doc = Some((n, mark));
            self.last_step = false;
            return;
        }
        let ctx = self.ctx;
        self.last_step = false;
        match (kind(t), ctx) {
            (Kind::Step, Ctx::Background | Ctx::Scenario) => self.last_step = true,
            (Kind::Feature, Ctx::Before) => {
                self.feature_ids = own;
                self.rule_ids.clear();
                self.scenario_seen = false;
                self.ctx = Ctx::Desc;
            }
            (Kind::Rule, c) if c != Ctx::Before => {
                self.rule_ids = own;
                self.scenario_seen = false;
                self.ctx = Ctx::Desc;
            }
            (Kind::Scenario, c) if c != Ctx::Before => {
                for id in self.feature_ids.iter().chain(&self.rule_ids).chain(&own) {
                    self.found.insert((n, id.clone()));
                }
                self.scenario_seen = true;
                self.ctx = Ctx::Scenario;
            }
            (Kind::Background, Ctx::Desc | Ctx::Background) if !self.scenario_seen => {
                self.ctx = Ctx::Background;
            }
            (Kind::Examples, Ctx::Scenario | Ctx::Examples) => self.ctx = Ctx::Examples,
            _ if ctx == Ctx::Before => self.error(n, "text before the feature"),
            _ => {}
        }
    }

    /// Ends the file. It gives the first wrong line, or the scenarios when no line is wrong.
    fn finish(mut self) -> Result<BTreeSet<(usize, String)>, Refusal> {
        self.close_group(Target::Other);
        if let Some((line, _)) = self.doc {
            self.error(line, "the doc string does not end");
        }
        match self.errors.iter().min_by_key(|(line, _)| *line) {
            Some(&(line, reason)) => Err(Refusal::Line { line, reason }),
            None => Ok(self.found),
        }
    }
}

/// The kind of a line that is not empty, not a comment and not a tag. `t` has no whitespace
/// before it.
fn kind(t: &str) -> Kind {
    let any = |words: &[&str]| words.iter().any(|w| t.starts_with(*w));
    if any(&["Feature:", "Ability:", "Business Need:"]) {
        Kind::Feature
    } else if any(&["Rule:"]) {
        Kind::Rule
    } else if any(&["Background:"]) {
        Kind::Background
    } else if any(&[
        "Scenario:",
        "Example:",
        "Scenario Outline:",
        "Scenario Template:",
    ]) {
        Kind::Scenario
    } else if any(&["Examples:", "Scenarios:"]) {
        Kind::Examples
    } else if any(&["Given ", "When ", "Then ", "And ", "But ", "* "]) {
        Kind::Step
    } else {
        Kind::Text
    }
}

/// The word of a language comment such as `# language: fr`, when `t` is one. Whitespace can be
/// before and after `#`, `language`, `:` and the word. The word has the letters `a` to `z` and `A`
/// to `Z`, `-` and `_`, and nothing else.
fn language_word(t: &str) -> Option<&str> {
    let rest = t
        .strip_prefix('#')?
        .trim_start()
        .strip_prefix("language")?
        .trim_start()
        .strip_prefix(':')?
        .trim_start();
    let len = rest
        .bytes()
        .take_while(|b| b.is_ascii_alphabetic() || *b == b'-' || *b == b'_')
        .count();
    let (word, tail) = rest.split_at(len);
    (len > 0 && tail.trim().is_empty()).then_some(word)
}

/// Whether a tag names a requirement: it starts with `RQ-`, in small letters or in capitals.
fn is_rq(name: &str) -> bool {
    name.len() >= 3 && name.as_bytes()[..3].eq_ignore_ascii_case(b"RQ-")
}

/// The tag line without its comment. A comment starts at a `#` with a space or a tab before it.
fn cut_comment(t: &str) -> &str {
    let bytes = t.as_bytes();
    (1..bytes.len())
        .find(|&i| bytes[i] == b'#' && matches!(bytes[i - 1], b' ' | b'\t'))
        .map_or(t, |i| &t[..i])
}
