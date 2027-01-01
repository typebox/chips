//! Reads a file of Python as far as chips needs it: the line of each test, with each id that its
//! tags name. A tag is a decorator whose name ends with `requirement`. A tag belongs to the next
//! statement that is no decorator: a test function, or a class with a test in it. A test is a
//! function whose name starts with `test`, in no other function and in test classes only. The
//! statements come from the lexer, which also refuses a string or a bracket that does not end.

use crate::lex::{self, Kind, Token};
use chips_core::Refusal;
use chips_tests::TaggedTests;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// The reason for a tag with another form than `requirement("id")`.
const TAG_FORM: &str = "a tag must have one form: requirement(\"id\") with one plain string, no letter before the quote and no backslash in the string";

/// The reason for a tag whose string is no id of the list.
const NOT_AN_ID: &str = "a tag names no requirement of the list: use an id of chips find";

/// The reason for a tag that is not on a test, nor on a class with a test in it.
const TAG_TARGET: &str = "a tag must stand on a test: a function whose name starts with test, in no other function, in a class whose name starts with Test or whose base ends with TestCase. On a class, the tag needs such a test in it";

/// The reason for the words `mark.requirement` in other code than a tag.
const MARK: &str = "mark.requirement is only for a tag: write it with @ above the test or its class, and not in other code";

/// A tag that is read: the line of its `@` and its id.
type Tag<'a> = (usize, &'a str);

/// A class that is open: whether it is a test class, the ids of its tags, the line of each of its
/// tags, and the number of tests that were found before it opened.
struct ClassBlock<'a> {
    /// True for a test class: its name starts with `Test`, or a word after its name ends with
    /// `TestCase`.
    test: bool,
    /// The distinct ids of its tags, in the order of their bytes.
    ids: Vec<&'a str>,
    /// The line of each of its tags.
    tag_lines: Vec<usize>,
    /// The number of tests found before the class opened.
    tests_before: usize,
}

/// What an open statement is, for the tests in it.
enum Block<'a> {
    /// A statement that is no function and no class, such as `if` or an assignment.
    Other,
    /// A function. Nothing in it is a test.
    Def,
    /// A class.
    Class(ClassBlock<'a>),
}

/// An open statement: its indentation, and what it is.
struct Entry<'a> {
    /// The indentation of the statement.
    indent: usize,
    /// What the statement is.
    block: Block<'a>,
}

/// The state of the check of one file: the open statements, the tags that wait for their
/// statement, and what is found.
struct Checker<'a, 'i> {
    /// The ids of the requirements of the list.
    ids: &'i HashSet<&'i str>,
    /// The open statements, the innermost last. Their indentation grows from the bottom up.
    stack: Vec<Entry<'a>>,
    /// The number of open statements that a test cannot be in: functions, and classes that are no
    /// test class.
    blocked: usize,
    /// The number of open classes that each id is a tag of. A test has each of these ids.
    active: BTreeMap<&'a str, usize>,
    /// The number of tests found so far.
    tests: usize,
    /// The tags that wait for the next statement that is no decorator.
    pending: Vec<Tag<'a>>,
    /// The tests found, as the line of each one and the id.
    found: TaggedTests,
    /// Each mistake, with its line and its reason, in the order that the reader finds them.
    wrong: Vec<(usize, &'static str)>,
}

/// Reads the tests of a file of Python: the line of each test, with each id that its tags name.
/// `text` is the file, without its U+FEFF at the start, and `ids` are the ids of the requirements
/// of the list.
///
/// # Errors
///
/// The first wrong line of the file, when chips refuses it. A string that does not end comes
/// before all other mistakes, and then a bracket that does not end. Among the other mistakes, the
/// one with the lowest line comes first.
pub(crate) fn tagged_tests(text: &str, ids: &HashSet<&str>) -> Result<TaggedTests, Refusal> {
    let mut check = Checker {
        ids,
        stack: Vec::new(),
        blocked: 0,
        active: BTreeMap::new(),
        tests: 0,
        pending: Vec::new(),
        found: TaggedTests::new(),
        wrong: Vec::new(),
    };
    lex::scan(text, &mut |tokens, indent| check.statement(tokens, indent))?;
    check.finish()
}

/// Whether the token is the word `word`.
fn is_word(token: Option<&Token<'_>>, word: &str) -> bool {
    matches!(token, Some(Token { kind: Kind::Word(w), .. }) if *w == word)
}

/// Whether the token is the mark `c`.
fn is_ch(token: Option<&Token<'_>>, c: char) -> bool {
    matches!(token, Some(Token { kind: Kind::Ch(x), .. }) if *x == c)
}

/// The word at `i`, when there is one.
fn word_at<'a>(t: &[Token<'a>], i: usize) -> Option<&'a str> {
    t.get(i).and_then(|tok| match tok.kind {
        Kind::Word(w) => Some(w),
        _ => None,
    })
}

/// The name of a decorator, which starts at the word after the `@`: words with a `.` between them.
/// It gives the place after the name, and the last word of it. A decorator with no word at that
/// place has the place 1 and no last word.
fn dotted_name<'a>(t: &[Token<'a>]) -> (usize, Option<&'a str>) {
    let Some(mut last) = word_at(t, 1) else {
        return (1, None);
    };
    let mut end = 2;
    while is_ch(t.get(end), '.') {
        let Some(w) = word_at(t, end + 1) else {
            break;
        };
        last = w;
        end += 2;
    }
    (end, Some(last))
}

/// The id of a tag, when the tokens after its name are `(`, one string of the tag form, an optional
/// `,`, and `)`, and nothing after them.
fn tag_id<'a>(rest: &[Token<'a>]) -> Option<&'a str> {
    let [
        open,
        Token {
            kind: Kind::Str(Some(id)),
            ..
        },
        tail @ ..,
    ] = rest
    else {
        return None;
    };
    let closed = match tail {
        [close] => is_ch(Some(close), ')'),
        [comma, close] => is_ch(Some(comma), ',') && is_ch(Some(close), ')'),
        _ => false,
    };
    (is_ch(Some(open), '(') && closed).then_some(*id)
}

/// The index of the `def` of a function statement: 0 for `def`, 1 for `async def`.
fn def_index(t: &[Token<'_>]) -> Option<usize> {
    if is_word(t.first(), "def") {
        Some(0)
    } else if is_word(t.first(), "async") && is_word(t.get(1), "def") {
        Some(1)
    } else {
        None
    }
}

impl<'a> Checker<'a, '_> {
    /// Reads one statement with its indentation.
    fn statement(&mut self, t: &[Token<'a>], indent: usize) {
        self.close_to(indent);
        let (block, tag_name) = if is_ch(t.first(), '@') {
            (Block::Other, self.decorator(t))
        } else {
            (self.target(t), None)
        };
        // The name of a tag is the only place where `mark.requirement` is allowed.
        let name = tag_name.map_or(0..0, |end| 1..end);
        for i in 0..t.len().saturating_sub(2) {
            let is_mark = matches!(t[i].kind, Kind::Word("mark"))
                && is_ch(t.get(i + 1), '.')
                && is_word(t.get(i + 2), "requirement");
            if is_mark && !name.contains(&i) {
                self.wrong.push((t[i].line, MARK));
            }
        }
        self.push(indent, block);
    }

    /// Reads the decorator `t`. When its name ends with `requirement`, it is a tag: it waits for its
    /// statement, or it is refused. It gives the place after the name of a tag.
    fn decorator(&mut self, t: &[Token<'a>]) -> Option<usize> {
        let (end, last) = dotted_name(t);
        if last != Some("requirement") {
            return None;
        }
        let line = t[0].line;
        match tag_id(&t[end..]) {
            None => self.wrong.push((line, TAG_FORM)),
            Some(id) if self.ids.contains(id) => self.pending.push((line, id)),
            Some(_) => self.wrong.push((line, NOT_AN_ID)),
        }
        Some(end)
    }

    /// Reads a statement that a tag can stand on: a function, or a class. The tags that wait belong
    /// to it. Any other statement refuses them. It gives the block of the statement.
    fn target(&mut self, t: &[Token<'a>]) -> Block<'a> {
        let pending = std::mem::take(&mut self.pending);
        if let Some(d) = def_index(t) {
            let test = word_at(t, d + 1).is_some_and(|n| n.starts_with("test"));
            if test && self.blocked == 0 {
                self.emit(t[0].line, &pending);
            } else {
                self.refuse(&pending);
            }
            return Block::Def;
        }
        if is_word(t.first(), "class") {
            let test = word_at(t, 1).is_some_and(|n| {
                n.starts_with("Test")
                    || t[2..]
                        .iter()
                        .any(|x| matches!(x.kind, Kind::Word(w) if w.ends_with("TestCase")))
            });
            let ids: BTreeSet<&'a str> = pending.iter().map(|&(_, id)| id).collect();
            return Block::Class(ClassBlock {
                test,
                ids: ids.into_iter().collect(),
                tag_lines: pending.iter().map(|&(line, _)| line).collect(),
                tests_before: self.tests,
            });
        }
        self.refuse(&pending);
        Block::Other
    }

    /// Refuses each tag of `tags`, on its line.
    fn refuse(&mut self, tags: &[Tag<'a>]) {
        for &(line, _) in tags {
            self.wrong.push((line, TAG_TARGET));
        }
    }

    /// Adds a test at `line`, with the tags of `own` and each id of an open class. A test in a
    /// class is found while the class is open, so the class counts it.
    fn emit(&mut self, line: usize, own: &[Tag<'a>]) {
        self.tests += 1;
        for &(_, id) in own {
            self.found.insert((line, id.to_string()));
        }
        for id in self.active.keys() {
            self.found.insert((line, id.to_string()));
        }
    }

    /// Closes each open statement with an indentation of `indent` or more.
    fn close_to(&mut self, indent: usize) {
        while let Some(entry) = self.stack.pop_if(|e| e.indent >= indent) {
            self.leave(entry.block);
        }
    }

    /// Ends a statement with its block. A class with no test found in it refuses its tags.
    fn leave(&mut self, block: Block<'a>) {
        match block {
            Block::Other => {}
            Block::Def => self.blocked -= 1,
            Block::Class(class) => {
                if !class.test {
                    self.blocked -= 1;
                }
                for id in class.ids {
                    self.release(id);
                }
                if self.tests == class.tests_before {
                    for line in class.tag_lines {
                        self.wrong.push((line, TAG_TARGET));
                    }
                }
            }
        }
    }

    /// Takes one open class away from the count of an id.
    fn release(&mut self, id: &'a str) {
        let gone = {
            let count = self.active.entry(id).or_insert(1);
            *count -= 1;
            *count == 0
        };
        if gone {
            self.active.remove(id);
        }
    }

    /// Opens a statement with its block.
    fn push(&mut self, indent: usize, block: Block<'a>) {
        match &block {
            Block::Def | Block::Class(ClassBlock { test: false, .. }) => self.blocked += 1,
            Block::Other | Block::Class(_) => {}
        }
        if let Block::Class(class) = &block {
            for &id in &class.ids {
                *self.active.entry(id).or_insert(0) += 1;
            }
        }
        self.stack.push(Entry { indent, block });
    }

    /// Ends the file: closes each open statement, and refuses the tags that have no statement. It
    /// gives the tests, or the first wrong line. Of two mistakes on one line, the one found first
    /// is given.
    fn finish(mut self) -> Result<TaggedTests, Refusal> {
        self.close_to(0);
        let pending = std::mem::take(&mut self.pending);
        self.refuse(&pending);
        match self.wrong.iter().min_by_key(|&&(line, _)| line) {
            Some(&(line, reason)) => Err(Refusal::Line { line, reason }),
            None => Ok(self.found),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{MARK, NOT_AN_ID, TAG_FORM, TAG_TARGET, tagged_tests};
    use crate::lex::{BRACKET, STRING};
    use chips_core::Refusal;
    use std::collections::HashSet;

    /// The tests of `text` as (line, id), for the ids of the list of these tests.
    fn tests(text: &str) -> Result<Vec<(usize, String)>, Refusal> {
        let ids: HashSet<&str> = ["RQ-one-door", "RQ-back-door"].into_iter().collect();
        tagged_tests(text, &ids).map(|set| set.into_iter().collect())
    }

    /// The line and the reason of the refusal of `text`.
    fn refused(text: &str) -> (usize, &'static str) {
        match tests(text) {
            Err(Refusal::Line { line, reason }) => (line, reason),
            other => panic!("expected a refusal with a line, got {other:?}"),
        }
    }

    #[test]
    fn a_tag_on_a_test_is_on_the_line_of_its_def() {
        let text = "@pytest.mark.requirement(\"RQ-one-door\")\ndef test_a(): pass\n";
        assert_eq!(tests(text), Ok(vec![(2, "RQ-one-door".to_string())]));
    }

    #[test]
    fn a_tag_on_a_class_is_for_each_test_in_it_and_in_a_class_in_it() {
        let text = "@pytest.mark.requirement(\"RQ-back-door\")\nclass TestA:\n    def test_a(): pass\n    class B(TestCase):\n        def test_b(): pass\n";
        assert_eq!(
            tests(text),
            Ok(vec![
                (3, "RQ-back-door".to_string()),
                (5, "RQ-back-door".to_string())
            ])
        );
    }

    #[test]
    fn a_test_in_a_function_is_no_test_so_its_class_tag_is_refused() {
        let text = "@pytest.mark.requirement(\"RQ-one-door\")\nclass TestA:\n    def helper():\n        def test_a(): pass\n";
        assert_eq!(refused(text), (1, TAG_TARGET));
    }

    #[test]
    fn a_tab_counts_to_the_next_multiple_of_eight() {
        // With a tab of width 1, the test would be in the class: with width 8, it is in `helper`.
        let text = "@pytest.mark.requirement(\"RQ-one-door\")\nclass TestA:\n    def helper():\n\tdef test_a(): pass\n";
        assert_eq!(refused(text), (1, TAG_TARGET));
    }

    #[test]
    fn a_string_that_does_not_end_comes_before_a_wrong_tag() {
        let text = "@pytest.mark.requirement(\"nope\")\ndef test_a(): pass\nx = 'abc\n";
        assert_eq!(refused(text), (3, STRING));
    }

    #[test]
    fn a_bracket_that_does_not_end_comes_before_a_wrong_tag() {
        let text = "@pytest.mark.requirement(\"nope\")\ndef test_a(): pass\ny = (1,\n";
        assert_eq!(refused(text), (3, BRACKET));
    }

    #[test]
    fn a_tag_with_a_backslash_in_its_string_has_the_wrong_form() {
        let text = "@pytest.mark.requirement(\"RQ-one\\x\")\ndef test_a(): pass\n";
        assert_eq!(refused(text), (1, TAG_FORM));
    }

    #[test]
    fn an_id_that_is_not_in_the_list_is_refused() {
        let text = "@pytest.mark.requirement(\"RQ-nope\")\ndef test_a(): pass\n";
        assert_eq!(refused(text), (1, NOT_AN_ID));
    }

    #[test]
    fn the_words_mark_requirement_in_other_code_are_refused() {
        assert_eq!(refused("needs = pytest.mark.requirement\n"), (1, MARK));
        assert_eq!(tests("x = mark.a.requirement\n"), Ok(Vec::new()));
        assert_eq!(tests("s = \"mark.requirement\"\n"), Ok(Vec::new()));
    }

    #[test]
    fn a_class_with_a_testcase_word_in_its_bases_is_a_test_class() {
        let text = "@pytest.mark.requirement(\"RQ-one-door\")\nclass A(unittest.TestCase):\n    def test_a(self): pass\n";
        assert_eq!(tests(text), Ok(vec![(3, "RQ-one-door".to_string())]));
    }

    #[test]
    fn a_class_ends_at_a_statement_with_its_own_indentation() {
        let text = "@pytest.mark.requirement(\"RQ-one-door\")\nclass TestA:\n    def test_a(): pass\n@pytest.mark.requirement(\"RQ-back-door\")\ndef test_b(): pass\n";
        assert_eq!(
            tests(text),
            Ok(vec![
                (3, "RQ-one-door".to_string()),
                (5, "RQ-back-door".to_string())
            ])
        );
    }

    #[test]
    fn a_comment_with_no_space_before_it_does_not_end_a_class() {
        let text = "@pytest.mark.requirement(\"RQ-one-door\")\nclass TestA:\n    def test_a(): pass\n#x\n    def test_b(): pass\n";
        assert_eq!(
            tests(text),
            Ok(vec![
                (3, "RQ-one-door".to_string()),
                (5, "RQ-one-door".to_string())
            ])
        );
    }

    #[test]
    fn a_backslash_that_joins_lines_sets_the_indentation_before_the_first_word() {
        // The line with only `\` has the width 4, so the test is in the class.
        let text =
            "@pytest.mark.requirement(\"RQ-one-door\")\nclass TestA:\n    \\\ndef test_a(): pass\n";
        assert_eq!(tests(text), Ok(vec![(4, "RQ-one-door".to_string())]));
    }

    #[test]
    fn a_hole_with_a_string_that_holds_a_quote_is_code_and_not_text() {
        let text =
            "x = f\"{'\"'}\"\n@pytest.mark.requirement(\"RQ-one-door\")\ndef test_a(): pass\n";
        assert_eq!(tests(text), Ok(vec![(3, "RQ-one-door".to_string())]));
    }

    #[test]
    fn a_format_with_a_hole_in_brackets_ends_at_the_right_brace() {
        let text = "x = f\"{a:{b['\"']}}\"\n@pytest.mark.requirement(\"RQ-one-door\")\ndef test_a(): pass\n";
        assert_eq!(tests(text), Ok(vec![(3, "RQ-one-door".to_string())]));
    }

    #[test]
    fn an_unended_string_in_a_hole_on_a_later_line_names_the_outer_line() {
        let text = "x = 1\ny = f\"{\n'a\n}\"\n";
        assert_eq!(refused(text), (2, STRING));
    }

    #[test]
    fn a_format_with_a_hole_and_a_double_brace_reads_to_the_end() {
        let text = "x = f\"{{ {a:{b}} }}\"\n@pytest.mark.requirement(\"RQ-one-door\")\ndef test_a(): pass\n";
        assert_eq!(tests(text), Ok(vec![(3, "RQ-one-door".to_string())]));
    }

    #[test]
    fn many_nested_classes_do_not_overflow_and_each_tag_counts() {
        // Class 300 has the other id, so each test has both ids, once each.
        let mut text = String::new();
        for depth in 0..600 {
            let id = if depth == 300 {
                "RQ-back-door"
            } else {
                "RQ-one-door"
            };
            text.push_str(&format!(
                "{}@pytest.mark.requirement(\"{id}\")\n{}class TestC{depth}:\n",
                " ".repeat(depth),
                " ".repeat(depth)
            ));
        }
        text.push_str(&format!("{}def test_a(): pass\n", " ".repeat(600)));
        assert_eq!(
            tests(&text),
            Ok(vec![
                (1201, "RQ-back-door".to_string()),
                (1201, "RQ-one-door".to_string())
            ])
        );
    }

    #[test]
    fn a_thousand_same_tags_on_a_class_list_one_line_per_test() {
        let mut text = String::new();
        for _ in 0..1000 {
            text.push_str("@pytest.mark.requirement(\"RQ-one-door\")\n");
        }
        text.push_str("class TestA:\n");
        for n in 0..1000 {
            text.push_str(&format!("    def test_{n}(): pass\n"));
        }
        let listed = tests(&text).expect("the file is right");
        assert_eq!(listed.len(), 1000);
        assert_eq!(listed[0], (1002, "RQ-one-door".to_string()));
    }
}
