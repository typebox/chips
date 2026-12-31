//! Reads the files of C# as far as chips needs them: the line of each test, and the ids of the
//! requirements that its tags name. Every file is read in three steps. First its code is cut into
//! tokens, with the comments, the characters and the strings left out. Then the constants of all
//! files are known. Last, the tags are judged. Each step goes once through the tokens, and nothing
//! calls itself, so a text of any shape takes a time that grows with its size.

use chips_core::Refusal;
use chips_tests::TaggedTests;
use std::collections::{BTreeSet, HashMap, HashSet};

/// A line that chips refuses: its number, and the reason in words.
type Fault = (usize, &'static str);

const COMMENT: &str = "a comment does not end";
const CHARACTER: &str = "a character does not end";
const STRING: &str = "a string does not end";
const SECTION: &str = "a section does not end, so no ] closes it";
const TAG_FORM: &str = "a tag must be Requirement(\"id\") with one plain string and no backslash, or Requirement(Name)";
const NOT_AN_ID: &str = "a tag names no requirement of the list";
const NO_TEST: &str = "a tag must be on a test: a method after its section, with a test attribute";
const NO_CONSTANT: &str = "a tag names a constant that chips does not find as const string";
const UNCLEAR: &str = "a tag names a constant whose string chips cannot read as one plain string";
const TWO_STRINGS: &str = "a tag names a constant with two different strings";

/// The words that end the name of a test attribute, as in `[Fact]` or `[TestCase(1)]`.
const TEST_ENDINGS: [&str; 6] = [
    "Fact",
    "Theory",
    "Test",
    "TestCase",
    "TestCaseSource",
    "TestMethod",
];

/// The kind of a token of code. A word keeps its `@`, and a string has its text when it is a plain
/// string with no `$`, and an empty text otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tok<'a> {
    /// A word, such as a name or a keyword.
    Word(&'a str),
    /// A string of code.
    Str { text: &'a str, plain: bool },
    /// `[`
    Open,
    /// `]`
    Close,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `{`
    LBrace,
    /// `}`
    RBrace,
    /// `:`, which is not part of `::`.
    Colon,
    /// `::`
    Colons,
    /// `.`
    Dot,
    /// `=`
    Equals,
    /// `;`
    Semi,
    /// `,`
    Comma,
    /// Any other mark, such as a character or an operator.
    Other,
}

/// A token and the line where it starts.
type Token<'a> = (Tok<'a>, usize);

/// How a string ends: at a `"` with escapes, at a `"` with `""` pairs, or at a group of as many
/// quotes as the number in a raw string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    /// A string in `"`, with `\` as an escape.
    Plain,
    /// A string in `@"`, with `""` as a pair.
    Verbatim,
    /// A raw string, closed by at least this many `"`.
    Raw(usize),
}

/// A string that is open: its form, its number of `$`, the byte where its text starts, and its line.
#[derive(Clone, Copy, Debug)]
struct Open {
    form: Form,
    dollars: usize,
    from: usize,
    line: usize,
}

/// A part of a string that the lexer is in. A string at the top of the code is the bottom frame,
/// and each hole or format of it lies above it.
#[derive(Clone, Copy, Debug)]
enum Frame {
    /// The code of a hole, with the brackets open in it, and the string that holds the hole.
    Hole { depth: usize, string: Open },
    /// The text of a string.
    Text(Open),
    /// The format of a hole: its text up to the `}`.
    Format(Open),
}

impl Frame {
    /// The string that this frame belongs to.
    fn string(self) -> Open {
        match self {
            Frame::Hole { string, .. } | Frame::Text(string) | Frame::Format(string) => string,
        }
    }
}

/// Whether a character ends a line for chips: `\n`, `\r`, U+0085, U+2028 and U+2029.
fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// Whether a character is part of a word: a letter, a digit, `_`, or a character from U+0080 on
/// that is not whitespace.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || (!c.is_ascii() && !c.is_whitespace())
}

/// The number of bytes at the start of `rest` that are `mark`.
fn run(rest: &str, mark: u8) -> usize {
    rest.bytes().take_while(|&b| b == mark).count()
}

/// The start of a string at the start of `rest`: its length in bytes, its form, and its number of
/// `$`. A string has `$` and `@` before its `"`, and a raw string has three quotes or more.
fn string_start(rest: &str) -> Option<(usize, Form, usize)> {
    let bytes = rest.as_bytes();
    let prefix = bytes
        .iter()
        .take_while(|&&b| b == b'$' || b == b'@')
        .count();
    if bytes.get(prefix) != Some(&b'"') {
        return None;
    }
    let dollars = bytes[..prefix].iter().filter(|&&b| b == b'$').count();
    let verbatim = bytes[..prefix].contains(&b'@');
    let quotes = run(rest.get(prefix..).unwrap_or(""), b'"');
    if verbatim {
        Some((prefix + 1, Form::Verbatim, dollars))
    } else if quotes >= 3 {
        Some((prefix + quotes, Form::Raw(quotes), dollars))
    } else {
        Some((prefix + 1, Form::Plain, dollars))
    }
}

/// The length in bytes of the character that starts at `rest`, which begins with `'`. It ends at the
/// next `'`, and a `\` and the character after it are a pair. It must end on its line.
fn char_len(rest: &str) -> Option<usize> {
    let mut chars = rest.char_indices().skip(1);
    while let Some((i, c)) = chars.next() {
        if is_line_end(c) {
            return None;
        }
        match c {
            '\\' => {
                let (_, escaped) = chars.next()?;
                if is_line_end(escaped) {
                    return None;
                }
            }
            '\'' => return Some(i + 1),
            _ => {}
        }
    }
    None
}

/// Cuts the code of a file into tokens. A comment, a character and a string give no token of their
/// own, except that a string at the top of the code gives one. A part that does not end is the
/// wrong line.
fn lex(src: &str) -> Result<Vec<Token<'_>>, Fault> {
    let mut lx = Lexer {
        src,
        pos: 0,
        line: 1,
        stack: Vec::new(),
        out: Vec::new(),
    };
    while let Some(c) = lx.rest().chars().next() {
        match lx.stack.last().copied() {
            Some(Frame::Text(s)) => lx.text(s, c)?,
            Some(Frame::Format(s)) => lx.format(s, c)?,
            None | Some(Frame::Hole { .. }) => lx.code(c)?,
        }
    }
    if !lx.stack.is_empty() {
        return Err(lx.fail(lx.line, STRING));
    }
    Ok(lx.out)
}

/// The state of the lexer: the text, where it is, the line there, the frames of the strings that
/// are open, and the tokens of the code so far.
struct Lexer<'a> {
    src: &'a str,
    /// The byte where the next part starts. It is always a character boundary.
    pos: usize,
    /// The line of `pos`, from 1. A line counts only the `\n` before it.
    line: usize,
    /// The open strings, the holes and the formats, the last one on top. Empty in the code.
    stack: Vec<Frame>,
    out: Vec<Token<'a>>,
}

impl<'a> Lexer<'a> {
    /// The text from `pos` to the end.
    fn rest(&self) -> &'a str {
        let src: &'a str = self.src;
        src.get(self.pos..).unwrap_or("")
    }

    /// Moves `pos` on by `n` bytes, and counts the `\n` that it passes.
    fn go(&mut self, n: usize) -> Result<(), Fault> {
        let to = self.pos + n;
        let passed = self.src.as_bytes().get(self.pos..to).unwrap_or(&[]);
        self.line += passed.iter().filter(|&&b| b == b'\n').count();
        self.pos = to;
        Ok(())
    }

    /// Adds a token on the current line. Only the code of the file has tokens.
    fn emit(&mut self, tok: Tok<'a>) {
        if self.stack.is_empty() {
            self.out.push((tok, self.line));
        }
    }

    /// The error for a part that does not end on `line`. In a string, the line is the one where the
    /// outer string starts, because the whole string does not end.
    fn fail(&self, line: usize, reason: &'static str) -> Fault {
        (self.stack.first().map_or(line, |f| f.string().line), reason)
    }

    /// Whether `pos` is the first character that is not whitespace on its line.
    fn starts_line(&self) -> bool {
        let before = self.src.get(..self.pos).unwrap_or("");
        match before
            .chars()
            .rev()
            .find(|&c| is_line_end(c) || !c.is_whitespace())
        {
            None => true,
            Some(c) => is_line_end(c),
        }
    }

    /// Reads a character of code, outside a string or in the code of a hole.
    fn code(&mut self, c: char) -> Result<(), Fault> {
        let rest = self.rest();
        let next = rest.get(c.len_utf8()..).and_then(|r| r.chars().next());
        if let Some(&Frame::Hole { depth, string }) = self.stack.last() {
            let top = self.stack.len() - 1;
            let frame = match c {
                // The format starts at the first `:` that is not in brackets, as in `{x:HH}`.
                ':' if depth == 0 => Frame::Format(string),
                '}' if depth == 0 => {
                    self.stack.pop();
                    return self.go(1);
                }
                '(' | '[' | '{' => Frame::Hole {
                    depth: depth + 1,
                    string,
                },
                ')' | ']' | '}' => Frame::Hole {
                    depth: depth.saturating_sub(1),
                    string,
                },
                _ => {
                    return self.code_other(c, rest, next);
                }
            };
            self.stack[top] = frame;
            return self.go(1);
        }
        self.code_other(c, rest, next)
    }

    /// Reads a character of code that the brackets of a hole do not decide.
    fn code_other(&mut self, c: char, rest: &'a str, next: Option<char>) -> Result<(), Fault> {
        let hole = matches!(self.stack.last(), Some(Frame::Hole { .. }));
        if c.is_whitespace() {
            self.go(c.len_utf8())
        } else if (c == '#' && !hole && self.starts_line()) || (c == '/' && next == Some('/')) {
            let end = rest.find(is_line_end).unwrap_or(rest.len());
            self.go(end)
        } else if c == '/' && next == Some('*') {
            let end = rest[2..]
                .find("*/")
                .ok_or_else(|| self.fail(self.line, COMMENT))?;
            self.go(end + 4)
        } else if let Some((len, form, dollars)) = string_start(rest) {
            let from = self.pos + len;
            let line = self.line;
            self.stack.push(Frame::Text(Open {
                form,
                dollars,
                from,
                line,
            }));
            self.go(len)
        } else if c == '\'' {
            let len = char_len(rest).ok_or_else(|| self.fail(self.line, CHARACTER))?;
            self.emit(Tok::Other);
            self.go(len)
        } else if is_word(c) || (c == '@' && next.is_some_and(is_word)) {
            let start = usize::from(c == '@');
            let len = start
                + rest[start..]
                    .find(|ch| !is_word(ch))
                    .unwrap_or(rest.len() - start);
            self.emit(Tok::Word(&rest[..len]));
            self.go(len)
        } else if c == '$' || c == '@' {
            // No string starts in this run of `$` and `@`, so the whole run is one mark.
            let len = rest.find(|ch| ch != '$' && ch != '@').unwrap_or(rest.len());
            self.emit(Tok::Other);
            self.go(len)
        } else if c == ':' && next == Some(':') {
            self.emit(Tok::Colons);
            self.go(2)
        } else {
            let tok = match c {
                '[' => Tok::Open,
                ']' => Tok::Close,
                '(' => Tok::LParen,
                ')' => Tok::RParen,
                '{' => Tok::LBrace,
                '}' => Tok::RBrace,
                ':' => Tok::Colon,
                '.' => Tok::Dot,
                '=' => Tok::Equals,
                ';' => Tok::Semi,
                ',' => Tok::Comma,
                _ => Tok::Other,
            };
            self.emit(tok);
            self.go(c.len_utf8())
        }
    }

    /// Reads a character of the text of a string `s`. A hole starts at a `{` after the `$`.
    fn text(&mut self, s: Open, c: char) -> Result<(), Fault> {
        let rest = self.rest();
        let next = rest.get(c.len_utf8()..).and_then(|r| r.chars().next());
        match (s.form, c) {
            (Form::Raw(quotes), '"') => {
                let n = run(rest, b'"');
                if n >= quotes {
                    self.close(s, n)
                } else {
                    self.go(n)
                }
            }
            (Form::Raw(_), '{') if s.dollars > 0 => {
                let n = run(rest, b'{');
                if n >= s.dollars {
                    self.hole(s, n)
                } else {
                    self.go(n)
                }
            }
            (Form::Verbatim, '"') if next == Some('"') => self.go(2),
            (Form::Plain | Form::Verbatim, '"') => self.close(s, 1),
            (Form::Plain, '\\') => match next {
                Some(escaped) if !is_line_end(escaped) => self.go(1 + escaped.len_utf8()),
                _ => Err(self.fail(self.line, STRING)),
            },
            (Form::Plain, _) if is_line_end(c) => Err(self.fail(self.line, STRING)),
            (_, '{') if s.dollars > 0 => {
                if next == Some('{') {
                    self.go(2)
                } else {
                    self.hole(s, 1)
                }
            }
            _ => self.go(c.len_utf8()),
        }
    }

    /// Closes the string `s` at `pos`, and goes on past its `n` bytes of quotes. A string at the top
    /// of the code gives its token, with its text when it is a plain string with no `$`.
    fn close(&mut self, s: Open, n: usize) -> Result<(), Fault> {
        let src = self.src;
        let plain = s.form == Form::Plain && s.dollars == 0;
        let text = if plain {
            src.get(s.from..self.pos).unwrap_or("")
        } else {
            ""
        };
        self.stack.pop();
        if self.stack.is_empty() {
            self.out.push((Tok::Str { text, plain }, s.line));
        }
        self.go(n)
    }

    /// Starts a hole of the string `s`, and goes on past its `n` bytes of `{`.
    fn hole(&mut self, s: Open, n: usize) -> Result<(), Fault> {
        self.stack.push(Frame::Hole {
            depth: 0,
            string: s,
        });
        self.go(n)
    }

    /// Reads a character of the format of a hole: the text up to its `}`.
    fn format(&mut self, s: Open, c: char) -> Result<(), Fault> {
        let plain = s.form == Form::Plain;
        let next = self
            .rest()
            .get(c.len_utf8()..)
            .and_then(|r| r.chars().next());
        match c {
            '}' => {
                self.stack.pop();
                self.go(1)
            }
            '\\' if plain => match next {
                Some(escaped) if !is_line_end(escaped) => self.go(1 + escaped.len_utf8()),
                _ => Err(self.fail(self.line, STRING)),
            },
            _ if plain && is_line_end(c) => Err(self.fail(self.line, STRING)),
            _ => self.go(c.len_utf8()),
        }
    }
}

/// The constants of all files: for each name, the string of each constant with that name, or
/// `None` where that constant has no clear string.
type Constants<'a> = HashMap<&'a str, Vec<Option<&'a str>>>;

/// Takes the constants of the declaration at `start`, which is `const string Name = "text"` with
/// more names after each `,`. It gives the index to go on from, or `None` when there is no such
/// declaration. A value that is no plain string ends the names at the next `;`.
fn declaration<'a>(tokens: &[Token<'a>], start: usize, found: &mut Constants<'a>) -> Option<usize> {
    let head = tokens.get(start..)?;
    let [
        (Tok::Word("const"), _),
        (Tok::Word("string"), _),
        (Tok::Word(name), _),
        (Tok::Equals, _),
        ..,
    ] = head
    else {
        return None;
    };
    let mut name: &'a str = name;
    let mut eq = start + 3;
    loop {
        let value = match (tokens.get(eq + 1), tokens.get(eq + 2)) {
            (Some((Tok::Str { text, plain: true }, _)), Some((Tok::Comma | Tok::Semi, _)))
                if !text.contains('\\') =>
            {
                Some(*text)
            }
            _ => None,
        };
        let Some(value) = value else {
            found.entry(name).or_default().push(None);
            let rest = tokens.get(eq + 1..).unwrap_or(&[]);
            return Some(match rest.iter().position(|(tok, _)| *tok == Tok::Semi) {
                Some(p) => eq + p + 2,
                None => tokens.len(),
            });
        };
        found.entry(name).or_default().push(Some(value));
        if let Some((Tok::Semi, _)) = tokens.get(eq + 2) {
            return Some(eq + 3);
        }
        match (tokens.get(eq + 3), tokens.get(eq + 4)) {
            (Some((Tok::Word(next), _)), Some((Tok::Equals, _))) => {
                name = *next;
                eq += 4;
            }
            _ => return Some(eq + 3),
        }
    }
}

/// Adds the constants of the tokens of one file to `found`.
fn constants<'a>(tokens: &[Token<'a>], found: &mut Constants<'a>) {
    let mut i = 0;
    while i < tokens.len() {
        i = declaration(tokens, i, found).unwrap_or(i + 1);
    }
}

/// What a tag names: a plain string, or the last word of a constant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arg<'a> {
    /// A string with no backslash, such as `"RQ-one-door"`.
    Text(&'a str),
    /// The last word of a dotted name, such as `OneDoor` in `Rq.OneDoor`.
    Name(&'a str),
}

/// The argument of a tag, when the tokens after its name are `(`, the argument and `)`.
fn tag_arg<'a>(form: &[Token<'a>]) -> Option<Arg<'a>> {
    let [(Tok::LParen, _), inner @ .., (Tok::RParen, _)] = form else {
        return None;
    };
    match inner {
        [(Tok::Str { text, plain: true }, _)] if !text.contains('\\') => Some(Arg::Text(text)),
        [(Tok::Word(first), _), tail @ ..] if tail.len() % 2 == 0 => {
            let mut last: &'a str = first;
            for pair in tail.chunks(2) {
                match pair {
                    [(Tok::Dot, _), (Tok::Word(word), _)] => last = *word,
                    _ => return None,
                }
            }
            Some(Arg::Name(last))
        }
        _ => None,
    }
}

/// The index of the `]` that closes the `[` at `open`, or `None` when no `]` does. Only the `[`
/// and `]` in code count.
fn section_end(tokens: &[Token<'_>], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (j, (tok, _)) in tokens.iter().enumerate().skip(open + 1) {
        match tok {
            Tok::Open => depth += 1,
            Tok::Close if depth == 0 => return Some(j),
            Tok::Close => depth -= 1,
            _ => {}
        }
    }
    None
}

/// Whether the `[` at `i` starts a section: it is the first code of the file, or the code before it
/// is `{`, `}`, `;` or the `]` that closes a section, at `last_close`.
fn starts_section(tokens: &[Token<'_>], i: usize, last_close: Option<usize>) -> bool {
    i == 0
        || matches!(
            tokens.get(i - 1),
            Some((Tok::LBrace | Tok::RBrace | Tok::Semi, _))
        )
        || last_close == Some(i - 1)
}

/// The state of the check of one file: the tags that wait for their method, and the tests found.
struct Checker<'a, 'c> {
    ids: &'c HashSet<&'c str>,
    consts: &'c Constants<'a>,
    /// The tags of the group of sections that is open: the line of each, and its id.
    pending: Vec<(usize, &'a str)>,
    /// Whether a section of the open group is a test attribute of its method.
    group_test: bool,
    /// Whether a group of sections is open, so that its method is the next code.
    group_open: bool,
    /// The line of each test with each id, as the list needs them.
    found: BTreeSet<(usize, String)>,
    /// The wrong line with the lowest number, and its reason.
    fault: Option<Fault>,
}

impl<'a> Checker<'a, '_> {
    /// Keeps the wrong line with the lowest number.
    fn fault(&mut self, line: usize, reason: &'static str) {
        if self.fault.is_none_or(|(kept, _)| line < kept) {
            self.fault = Some((line, reason));
        }
    }

    /// Reads the attributes of one section. A section with a word and a `:` at its start counts
    /// only when the word is `method`.
    fn section(&mut self, body: &[Token<'a>]) {
        let (method, body) = match body {
            [(Tok::Word(word), _), (Tok::Colon, _), rest @ ..] => (*word == "method", rest),
            _ => (true, body),
        };
        let mut depth = 0usize;
        let mut from = 0;
        for (j, (tok, _)) in body.iter().enumerate() {
            match tok {
                Tok::LParen | Tok::Open | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::Close | Tok::RBrace => depth = depth.saturating_sub(1),
                Tok::Comma if depth == 0 => {
                    self.attribute(body.get(from..j).unwrap_or(&[]), method);
                    from = j + 1;
                }
                _ => {}
            }
        }
        self.attribute(body.get(from..).unwrap_or(&[]), method);
        self.group_open = true;
    }

    /// Reads one attribute. Its name can make the method a test, and a tag in it joins the group.
    /// An attribute with no name is no tag and no mistake.
    fn attribute(&mut self, attr: &[Token<'a>], method: bool) {
        let mut k = usize::from(matches!(attr.first(), Some((Tok::Colons, _))));
        let Some(&(Tok::Word(first), line)) = attr.get(k) else {
            return;
        };
        let mut last: &'a str = first;
        k += 1;
        while let (Some((Tok::Dot | Tok::Colons, _)), Some((Tok::Word(word), _))) =
            (attr.get(k), attr.get(k + 1))
        {
            last = *word;
            k += 2;
        }
        let stem = last.strip_suffix("Attribute").unwrap_or(last);
        if method && TEST_ENDINGS.iter().any(|end| stem.ends_with(end)) {
            self.group_test = true;
        }
        if !matches!(last, "Requirement" | "RequirementAttribute") {
            return;
        }
        match tag_arg(attr.get(k..).unwrap_or(&[])) {
            None => self.fault(line, TAG_FORM),
            Some(Arg::Text(id)) => self.tag(line, id, method),
            Some(Arg::Name(name)) => match self.constant(name) {
                Ok(id) => self.tag(line, id, method),
                Err(reason) => self.fault(line, reason),
            },
        }
    }

    /// Judges a tag with the id `id` on `line`. It waits for its method, unless it is wrong.
    fn tag(&mut self, line: usize, id: &'a str, method: bool) {
        if !self.ids.contains(id) {
            self.fault(line, NOT_AN_ID);
        } else if !method {
            self.fault(line, NO_TEST);
        } else {
            self.pending.push((line, id));
        }
    }

    /// The string of the constant `name`. Each constant with this name must have one plain string,
    /// and they must all have the same one.
    fn constant(&self, name: &str) -> Result<&'a str, &'static str> {
        let values: &[Option<&'a str>] = self.consts.get(name).map_or(&[], |v| v.as_slice());
        if values.is_empty() {
            return Err(NO_CONSTANT);
        }
        let mut id: Option<&'a str> = None;
        for value in values {
            match (*value, id) {
                (None, _) => return Err(UNCLEAR),
                (Some(v), Some(kept)) if kept != v => return Err(TWO_STRINGS),
                (Some(v), _) => id = Some(v),
            }
        }
        id.ok_or(NO_CONSTANT)
    }

    /// Ends the open group at the token `start`. The code from there is the method of its tags,
    /// when it has a `(` after at least one word, and no word that makes a class. It gives the index
    /// to go on from.
    fn head(&mut self, tokens: &[Token<'a>], start: usize) -> usize {
        let pending = std::mem::take(&mut self.pending);
        let test = self.group_test;
        self.group_open = false;
        self.group_test = false;
        if pending.is_empty() {
            return start;
        }
        let mut j = start;
        let mut last: Option<usize> = None;
        let mut class = false;
        while let Some(&(tok, line)) = tokens.get(j) {
            match tok {
                Tok::LParen | Tok::Semi | Tok::LBrace | Tok::RBrace | Tok::Equals => break,
                Tok::Word(word) => {
                    last = Some(line);
                    class |= matches!(word, "class" | "struct" | "record" | "delegate");
                }
                _ => {}
            }
            j += 1;
        }
        let paren = matches!(tokens.get(j), Some((Tok::LParen, _)));
        match last {
            Some(line) if paren && !class && test => {
                for (_, id) in pending {
                    self.found.insert((line, id.to_string()));
                }
            }
            _ => {
                for (tag_line, _) in pending {
                    self.fault(tag_line, NO_TEST);
                }
            }
        }
        j
    }
}

/// Checks the tokens of one file against the ids and the constants: the tags, and the methods that
/// they belong to. It gives the tests with their ids, or the first wrong line.
fn check<'a>(
    tokens: &[Token<'a>],
    ids: &HashSet<&str>,
    consts: &Constants<'a>,
) -> Result<TaggedTests, Fault> {
    let mut c = Checker {
        ids,
        consts,
        pending: Vec::new(),
        group_test: false,
        group_open: false,
        found: BTreeSet::new(),
        fault: None,
    };
    let mut last_close = None;
    let mut i = 0;
    while let Some(&(tok, line)) = tokens.get(i) {
        if tok == Tok::Open && starts_section(tokens, i, last_close) {
            let Some(end) = section_end(tokens, i) else {
                // The rest of the file belongs to this section, so no tag after it has a method.
                c.fault(line, SECTION);
                break;
            };
            c.section(tokens.get(i + 1..end).unwrap_or(&[]));
            last_close = Some(end);
            i = end + 1;
        } else if c.group_open {
            i = c.head(tokens, i);
        } else {
            i += 1;
        }
    }
    c.head(tokens, tokens.len());
    match c.fault {
        Some(fault) => Err(fault),
        None => Ok(c.found),
    }
}

/// Reads the tests of all files of a list, which are given as their texts. For each file, it gives
/// the line of each test with each id that its tags name, or the first wrong line. Its result has
/// one answer for each text, in the same order. The constants of every file that can be lexed are
/// known to the tags of all files.
pub fn tagged_tests(texts: &[&str], ids: &HashSet<&str>) -> Vec<Result<TaggedTests, Refusal>> {
    let lexed: Vec<Result<Vec<Token<'_>>, Fault>> = texts.iter().map(|&text| lex(text)).collect();
    let mut consts = Constants::new();
    for tokens in lexed.iter().filter_map(|r| r.as_ref().ok()) {
        constants(tokens, &mut consts);
    }
    lexed
        .iter()
        .map(|r| match r {
            Ok(tokens) => check(tokens, ids, &consts),
            Err(fault) => Err(*fault),
        })
        .map(|r| r.map_err(|(line, reason)| Refusal::Line { line, reason }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: &str = "RQ-one-door";

    /// The tests of one file, as the reader gives them: the line of each test, with each id.
    fn read(text: &str) -> Result<Vec<(usize, String)>, Fault> {
        read_all(&[text])
    }

    /// The tests of the first file, with the constants of all of them.
    fn read_all(texts: &[&str]) -> Result<Vec<(usize, String)>, Fault> {
        let ids: HashSet<&str> = [ONE, "RQ-back-door"].into_iter().collect();
        match tagged_tests(texts, &ids).into_iter().next() {
            Some(Ok(found)) => Ok(found.into_iter().collect()),
            Some(Err(Refusal::Line { line, reason })) => Err((line, reason)),
            other => panic!("no line for the text: {other:?}"),
        }
    }

    /// A test with the attribute `tag` on its method, which is on the second line.
    fn test_with(tag: &str) -> String {
        format!("[Fact, {tag}]\npublic void Opens() {{ }}\n")
    }

    #[test]
    fn a_tag_on_a_test_names_the_line_of_its_method() {
        let text = format!("[Fact]\n[Requirement(\"{ONE}\")]\npublic void Opens() {{ }}\n");
        assert_eq!(read(&text), Ok(vec![(3, ONE.to_string())]));
    }

    #[test]
    fn a_tag_in_a_comment_or_a_region_is_no_tag() {
        let text = format!("// [Requirement(\"{ONE}\")]\n#region Bob's door\n/* [Fact] */\n");
        assert_eq!(read(&text), Ok(vec![]));
    }

    #[test]
    fn a_quote_in_a_character_starts_no_string() {
        let text = format!(
            "char q = '\"';\n{}",
            test_with("Requirement(\"RQ-one-door\")")
        );
        assert_eq!(read(&text), Ok(vec![(3, ONE.to_string())]));
    }

    #[test]
    fn a_string_with_a_hole_holds_code_that_is_no_tag() {
        let text = format!(
            "string S = $\"{{x => {{ [Requirement(\"RQ-back-door\")] }}}} {{doors[\"front\"]:HH'h'}}\";\n{}",
            test_with("Requirement(\"RQ-one-door\")")
        );
        assert_eq!(read(&text), Ok(vec![(3, ONE.to_string())]));
    }

    #[test]
    fn a_comment_in_a_hole_hides_the_closing_brace_until_its_line_end() {
        let text = "string S = $\"{a // } \"\n} /*\";\n[Fact, Requirement(\"RQ-one-door\")]\nvoid A() { }\n";
        assert_eq!(read(text), Ok(vec![(4, ONE.to_string())]));
    }

    #[test]
    fn a_raw_string_with_dollars_takes_only_a_group_of_braces_as_a_hole() {
        let text = "string S = $$\"\"\"{a} {{b[\"}\"]}} {{{c}}} /* \"\"\";\n[Fact, Requirement(\"RQ-one-door\")]\nvoid A() { }\n";
        assert_eq!(read(text), Ok(vec![(3, ONE.to_string())]));
    }

    #[test]
    fn a_comment_that_does_not_end_names_its_line() {
        assert_eq!(read("[Fact]\n/* a\n"), Err((2, COMMENT)));
    }

    #[test]
    fn a_string_in_a_hole_that_does_not_end_names_the_outer_string() {
        assert_eq!(read("x\nstring S = $\"{\n\"a\n}\";\n"), Err((2, STRING)));
    }

    #[test]
    fn a_plain_string_with_a_line_end_does_not_end() {
        assert_eq!(read("string S = \"a\r\";\n"), Err((1, STRING)));
    }

    #[test]
    fn the_first_wrong_line_is_the_lowest_one_but_a_lexing_error_wins() {
        let text = format!("[Requirement(\"RQ-no-door\")]\n{}", test_with("Fact"));
        assert_eq!(read(&text), Err((1, NOT_AN_ID)));
        assert_eq!(read("[Requirement]\n\"open\n"), Err((2, STRING)));
    }

    #[test]
    fn a_tag_with_another_form_names_its_line() {
        let text = format!("[Fact]\n[Requirement($\"{ONE}\")]\nvoid A() {{ }}\n");
        assert_eq!(read(&text), Err((2, TAG_FORM)));
        let verbatim = format!("[Fact]\n[Requirement(@\"{ONE}\")]\nvoid A() {{ }}\n");
        assert_eq!(read(&verbatim), Err((2, TAG_FORM)));
    }

    #[test]
    fn a_tag_on_a_class_or_a_method_that_is_no_test_is_wrong() {
        assert_eq!(
            read("[Requirement(\"RQ-one-door\")]\nclass A { }\n"),
            Err((1, NO_TEST))
        );
        let no_test = "[Requirement(\"RQ-one-door\")]\npublic void A() { }\n";
        assert_eq!(read(no_test), Err((1, NO_TEST)));
        let result = "[Fact]\n[return: Requirement(\"RQ-one-door\")]\nint A() { }\n";
        assert_eq!(read(result), Err((2, NO_TEST)));
    }

    #[test]
    fn a_test_attribute_is_read_from_the_method_section_only() {
        let method = "[method: Fact]\n[method : Requirement(\"RQ-one-door\")]\nvoid A() { }\n";
        assert_eq!(read(method), Ok(vec![(3, ONE.to_string())]));
        let result = "[return: Fact]\n[Requirement(\"RQ-one-door\")]\nint A() { }\n";
        assert_eq!(read(result), Err((2, NO_TEST)));
    }

    #[test]
    fn a_tag_before_an_open_section_has_no_method() {
        let text = "[Fact]\n[Requirement(\"RQ-one-door\")]\n[A\nvoid A() { }\n";
        assert_eq!(read(text), Err((2, NO_TEST)));
        assert_eq!(read("[Fact]\n[A(\n"), Err((2, SECTION)));
    }

    #[test]
    fn a_list_is_no_section_and_a_comma_inside_brackets_is_no_split() {
        let list = "var a = [[Requirement(\"RQ-one-door\")]];\n";
        assert_eq!(read(list), Ok(vec![]));
        let nested = "[Fact, A(1, Requirement(\"x\")), B[1, Requirement(\"x\")]]\nvoid A() { }\n";
        assert_eq!(read(nested), Ok(vec![]));
    }

    #[test]
    fn a_constant_in_another_file_gives_its_id() {
        let rq = "public static class Rq { public const string OneDoor = \"RQ-one-door\"; }";
        let test = "[Fact, Requirement(Rq.OneDoor)]\nvoid A() { }\n";
        assert_eq!(read_all(&[test, rq]), Ok(vec![(2, ONE.to_string())]));
    }

    #[test]
    fn a_constant_with_no_clear_string_or_two_strings_is_wrong() {
        let plus = "const string OneDoor = \"RQ-one-door\" + \"\";\n";
        let test = "[Fact, Requirement(OneDoor)]\nvoid A() { }\n";
        assert_eq!(read_all(&[test, plus]), Err((1, UNCLEAR)));
        let two = "const string OneDoor = \"RQ-one-door\";\n#if A\nconst string OneDoor = \"RQ-back-door\";\n#endif\n";
        assert_eq!(read_all(&[test, two]), Err((1, TWO_STRINGS)));
        assert_eq!(read_all(&[test]), Err((1, NO_CONSTANT)));
    }

    #[test]
    fn after_an_unclear_constant_no_name_of_its_declaration_counts() {
        let rq = "const string X = \"a\" + \"b\", OneDoor = \"RQ-one-door\";\n";
        let test = "[Fact, Requirement(OneDoor)]\nvoid A() { }\n";
        assert_eq!(read_all(&[test, rq]), Err((1, NO_CONSTANT)));
    }

    #[test]
    fn a_constant_with_a_second_name_after_a_comma_counts() {
        let rq = "const string X = \"RQ-back-door\", OneDoor = \"RQ-one-door\";\n";
        let test = "[Fact, Requirement(OneDoor)]\nvoid A() { }\n";
        assert_eq!(read_all(&[test, rq]), Ok(vec![(2, ONE.to_string())]));
    }

    #[test]
    fn a_name_with_an_at_sign_is_another_name() {
        assert_eq!(read("public void @class() { }\n"), Ok(vec![]));
        let at = "[Fact]\n[Requirement(\"RQ-one-door\")]\npublic void @class() { }\n";
        assert_eq!(read(at), Ok(vec![(3, ONE.to_string())]));
    }

    #[test]
    fn characters_of_many_bytes_do_not_panic() {
        let text = "char c = 'é';\n[Fact]\n[Requirement(\"RQ-one-door\")]\nvoid é() { }\n";
        assert_eq!(read(text), Ok(vec![(4, ONE.to_string())]));
        assert_eq!(read("char c = '\\é';\n"), Ok(vec![]));
        assert_eq!(read("string s = \"ü"), Err((1, STRING)));
        let word = "[Fact, Requirement\u{200b}(\"RQ-one-door\")]\nvoid A() { }\n";
        assert_eq!(read(word), Ok(vec![]));
    }

    #[test]
    fn long_texts_of_one_mark_are_read_in_one_pass() {
        assert_eq!(read(&"$".repeat(300_000)), Ok(vec![]));
        assert_eq!(read(&"[".repeat(300_000)), Err((1, SECTION)));
        assert_eq!(read(&"\"".repeat(300_001)), Err((1, STRING)));
        assert_eq!(read(&"$\"{".repeat(100_000)), Err((1, STRING)));
        assert_eq!(read(&"{[".repeat(300_000)), Err((1, SECTION)));
        // Each `$"{` opens a string and a hole, and each `}"` closes them again.
        let holes = "$\"{".repeat(100_000) + &"}\"".repeat(100_000);
        assert_eq!(read(&holes), Ok(vec![]));
        let many =
            "const string A = \"x\";\n".repeat(50_000) + &test_with("Requirement(\"RQ-one-door\")");
        assert_eq!(read(&many), Ok(vec![(50_002, ONE.to_string())]));
    }

    #[test]
    fn random_mixes_of_the_tricky_parts_never_panic() {
        const PARTS: &[&str] = &[
            "$",
            "@",
            "\"",
            "'",
            "\\",
            "{",
            "}",
            "(",
            ")",
            "[",
            "]",
            ":",
            "::",
            ".",
            "=",
            ";",
            ",",
            "/*",
            "*/",
            "//",
            "#",
            "\n",
            "\r",
            " ",
            "é",
            "\u{2028}",
            "\"\"\"",
            "const string ",
            "Requirement",
            "Fact",
            "class",
            "[Fact]",
            "\"RQ-one-door\"",
            "Rq.OneDoor",
            "void A() { }",
        ];
        let mut seed: u64 = 7;
        for _ in 0..20_000 {
            let mut text = String::new();
            for _ in 0..60 {
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                text.push_str(PARTS[(seed >> 33) as usize % PARTS.len()]);
            }
            let _ = read(&text);
        }
    }
}
