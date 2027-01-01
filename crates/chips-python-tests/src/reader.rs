//! Reads a file of Python as far as chips needs it: the line of each test, with each id that its
//! tags name. A tag is a decorator whose name ends with `requirement`. A tag belongs to the next
//! statement that is no decorator: a test function, or a class with a test in it. A test is a
//! function whose name starts with `test`, in no other function and in test classes only. The
//! statements come from the lexer, which also refuses a string or a bracket that does not end.

use crate::lex::{self, Kind, Token};
use chips_core::Refusal;
use chips_tests::TaggedTests;
use std::collections::{BTreeSet, HashSet};

/// The reason for a bracket that does not end.
const BRACKET: &str = "a bracket does not end";

/// The reason for a tag with another form than `requirement("id")`.
const TAG_FORM: &str = "a tag has one form: requirement(\"id\"), with one plain string and no \\";

/// The reason for a tag whose string is no id of the list.
const NOT_AN_ID: &str = "a tag names no requirement of the list";

/// The reason for a tag that is not on a test, nor on a class with a test in it.
const TAG_TARGET: &str = "a tag must be on a test, or on a class with a test in it";

/// The reason for the words `mark.requirement` in other code than a tag.
const MARK: &str = "mark.requirement is only for a tag, not for other code";

/// A tag that is read, with the line of its `@` and its id.
type Tag<'a> = (usize, &'a str);

/// What a statement is, for the tags that come before it and for the statements inside it.
enum Block<'a> {
    /// A statement that is no function and no class, such as `if` or an assignment.
    Other,
    /// A function. Nothing in it is a test.
    Def,
    /// A class. `test` is true for a test class. `ids` are the ids of its tags, and `tag_lines`
    /// the line of each of its tags. `has_test` is true once a test is in it.
    Class {
        test: bool,
        ids: BTreeSet<&'a str>,
        tag_lines: Vec<usize>,
        has_test: bool,
    },
}

/// A statement that is open: its indentation, and what it is.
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
    /// The number of open statements that a test cannot be in: functions, and classes that are
    /// no test class.
    blocked: usize,
    /// The tags that wait for the next statement that is no decorator.
    pending: Vec<Tag<'a>>,
    /// The tests found, as the line of each one and the id.
    found: TaggedTests,
    /// Each mistake, with its line and its reason.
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
        pending: Vec::new(),
        found: TaggedTests::new(),
        wrong: Vec::new(),
    };
    let open = lex::scan(text, &mut |tokens, indent| check.statement(tokens, indent))?;
    if let Some(line) = open {
        return Err(Refusal::Line {
            line,
            reason: BRACKET,
        });
    }
    check.finish()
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

/// Whether a token is the word `word`.
fn is_word(token: Option<&Token<'_>>, word: &str) -> bool {
    matches!(token, Some(Token { kind: Kind::Word(w), .. }) if *w == word)
}

/// The word of a token, when it is a word.
fn word_at<'a>(t: &[Token<'a>], i: usize) -> Option<&'a str> {
    match t.get(i) {
        Some(Token {
            kind: Kind::Word(w),
            ..
        }) => Some(w),
        _ => None,
    }
}

/// Whether a token is the mark `c`.
fn is_ch(token: Option<&Token<'_>>, c: char) -> bool {
    matches!(token, Some(Token { kind: Kind::Ch(x), .. }) if *x == c)
}

/// The name of a decorator, from the word after its `@`: words with a `.` between them. It gives
/// the place after the name, and the last word of it. A name with no word gives the place 1.
fn dotted_name<'a>(t: &[Token<'a>]) -> (usize, Option<&'a str>) {
    let mut i = 1;
    let mut last = None;
    if let Some(w) = word_at(t, i) {
        last = Some(w);
        i += 1;
        while is_ch(t.get(i), '.') {
            match word_at(t, i + 1) {
                Some(w) => {
                    last = Some(w);
                    i += 2;
                }
                None => break,
            }
        }
    }
    (i, last)
}

/// The id of a tag, when the tokens after its name are `(`, one plain string, an optional `,`, and
/// `)`, and nothing after them.
fn tag_string<'a>(rest: &[Token<'a>]) -> Option<&'a str> {
    let [open, string, tail @ ..] = rest else {
        return None;
    };
    let Kind::Str {
        text,
        tag_form: true,
    } = string.kind
    else {
        return None;
    };
    let close_ok = match tail {
        [close] => is_ch(Some(close), ')'),
        [comma, close] => is_ch(Some(comma), ',') && is_ch(Some(close), ')'),
        _ => false,
    };
    (is_ch(Some(open), '(') && close_ok).then_some(text)
}

impl<'a> Checker<'a, '_> {
    /// Reads one statement with its indentation.
    fn statement(&mut self, t: &[Token<'a>], indent: usize) {
        self.close_to(indent);
        // The name of a tag is exempt from the check of the words `mark.requirement`.
        let mut names = 1..1;
        let block = if is_ch(t.first(), '@') {
            let (end, last) = dotted_name(t);
            if last == Some("requirement") {
                self.tag(t, end);
                names = 1..end;
            }
            Block::Other
        } else {
            self.target(t)
        };
        for i in 0..t.len().saturating_sub(2) {
            let is_mark = matches!(t[i].kind, Kind::Word("mark"))
                && is_ch(t.get(i + 1), '.')
                && is_word(t.get(i + 2), "requirement");
            if is_mark && !names.contains(&i) {
                self.wrong.push((t[i].line, MARK));
            }
        }
        self.push(indent, block);
    }

    /// Reads the decorator `t` as a tag, when its name ends with `requirement`. The name runs to
    /// `end`. A tag with another form, or with an id that is not in the list, is refused.
    fn tag(&mut self, t: &[Token<'a>], end: usize) {
        let line = t[0].line;
        match tag_string(&t[end..]) {
            None => self.wrong.push((line, TAG_FORM)),
            Some(id) if self.ids.contains(id) => self.pending.push((line, id)),
            Some(_) => self.wrong.push((line, NOT_AN_ID)),
        }
    }

    /// Reads a statement that a tag can stand on: a function, or a class. The tags that wait
    /// belong to it. Another statement refuses them. It gives the block of the statement.
    fn target(&mut self, t: &[Token<'a>]) -> Block<'a> {
        let line = t[0].line;
        let pending = std::mem::take(&mut self.pending);
        if let Some(d) = def_index(t) {
            let name = word_at(t, d + 1);
            let test = name.is_some_and(|n| n.starts_with("test")) && self.blocked == 0;
            if test {
                self.emit(line, &pending);
            } else {
                self.refuse_tags(&pending);
            }
            return Block::Def;
        }
        if is_word(t.first(), "class") {
            let name = word_at(t, 1);
            let after = if name.is_some() { 2 } else { 1 };
            let test = name.is_some_and(|n| {
                n.starts_with("Test")
                    || t[after..]
                        .iter()
                        .any(|x| matches!(x.kind, Kind::Word(w) if w.ends_with("TestCase")))
            });
            return Block::Class {
                test,
                ids: pending.iter().map(|&(_, id)| id).collect(),
                tag_lines: pending.iter().map(|&(line, _)| line).collect(),
                has_test: false,
            };
        }
        self.refuse_tags(&pending);
        Block::Other
    }

    /// Refuses each tag of `tags`, on its line.
    fn refuse_tags(&mut self, tags: &[Tag<'a>]) {
        for &(line, _) in tags {
            self.wrong.push((line, TAG_TARGET));
        }
    }

    /// Adds each test at `line`: the tags of `own`, and the ids of each class that the test is in.
    /// Each of these classes has a test now.
    fn emit(&mut self, line: usize, own: &[Tag<'a>]) {
        let found = &mut self.found;
        for &(_, id) in own {
            found.insert((line, id.to_string()));
        }
        for entry in self.stack.iter_mut() {
            if let Block::Class { ids, has_test, .. } = &mut entry.block {
                *has_test = true;
                for id in ids.iter() {
                    found.insert((line, id.to_string()));
                }
            }
        }
    }

    /// Closes each open statement with an indentation of `indent` or more.
    fn close_to(&mut self, indent: usize) {
        while let Some(entry) = self.stack.last() {
            if entry.indent < indent {
                break;
            }
            let Some(entry) = self.stack.pop() else {
                break;
            };
            match entry.block {
                Block::Other => {}
                Block::Def => self.blocked -= 1,
                Block::Class {
                    test,
                    tag_lines,
                    has_test,
                    ..
                } => {
                    if !test {
                        self.blocked -= 1;
                    }
                    if !has_test {
                        for line in tag_lines {
                            self.wrong.push((line, TAG_TARGET));
                        }
                    }
                }
            }
        }
    }

    /// Opens a statement with its block.
    fn push(&mut self, indent: usize, block: Block<'a>) {
        if matches!(block, Block::Def | Block::Class { test: false, .. }) {
            self.blocked += 1;
        }
        self.stack.push(Entry { indent, block });
    }

    /// Ends the file: closes each open statement, and refuses the tags that have no statement.
    /// It gives the tests, or the first wrong line.
    fn finish(mut self) -> Result<TaggedTests, Refusal> {
        self.close_to(0);
        let pending = std::mem::take(&mut self.pending);
        self.refuse_tags(&pending);
        match self.wrong.iter().min() {
            Some(&(line, reason)) => Err(Refusal::Line { line, reason }),
            None => Ok(self.found),
        }
    }
}
