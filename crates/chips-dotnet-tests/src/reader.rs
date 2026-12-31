//! Reads the files of C# as far as chips needs them: the line of each test, and the ids of the
//! requirements that its tags name. Every file is read in three steps. First its code is cut into
//! tokens: a comment gives none, a character gives an `Other` token, and a string gives a `Str`
//! token when it is at the top of the code. Then the constants of all files are settled. Last, the
//! tags are read against the ids and the constants. Each step goes once through the tokens, and
//! nothing calls itself, so a text of any shape takes a time that grows with its size.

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
const CONSTANT_NOT_AN_ID: &str =
    "the string of this constant names no requirement of the list: change it to the id";
const NO_TEST: &str = "a tag must be on a test: a method after its section, with a test attribute";
const NO_CONSTANT: &str =
    "no constant of this name is in the files: write const string Name = \"RQ-id\";";
const UNCLEAR: &str = "this constant has no clear string: its value must be one plain string, as in const string Name = \"RQ-id\";";
const TWO_STRINGS: &str =
    "two constants of this name have different strings: keep one string for it";

/// The words that end the name of a test attribute, as in `[Fact]` or `[TestCase(1)]`.
const TEST_ENDINGS: [&str; 6] = [
    "Fact",
    "Theory",
    "Test",
    "TestCase",
    "TestCaseSource",
    "TestMethod",
];

/// The kind of a token of code. A word keeps its `@`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tok<'a> {
    /// A word, such as a name or a keyword.
    Word(&'a str),
    /// A string of code. Its text is given only for a plain string with no `$` and no backslash,
    /// the only string that a tag or a constant can use.
    Str(Option<&'a str>),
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
struct OpenString {
    form: Form,
    dollars: usize,
    from: usize,
    line: usize,
}

/// A part that the lexer is in while a string is open. The string at the top of the code is the
/// bottom frame, and each hole and format of it lies above it.
#[derive(Clone, Copy, Debug)]
enum Frame {
    /// The code of a hole, with the brackets open in it, and the string that holds the hole.
    Hole { depth: usize, string: OpenString },
    /// The text of a string.
    Text(OpenString),
    /// The format of a hole: its text up to the `}`.
    Format(OpenString),
}

impl Frame {
    /// The string that this frame belongs to.
    fn string(self) -> OpenString {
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

/// The character after `c`, which starts `rest`.
fn next_char(rest: &str, c: char) -> Option<char> {
    rest[c.len_utf8()..].chars().next()
}

/// The number of bytes at the start of `rest` that are `mark`.
fn run(rest: &str, mark: u8) -> usize {
    rest.bytes().take_while(|&b| b == mark).count()
}

/// Where a string starts. The `marks` bytes before it are no string, and the `len` bytes from there
/// are its opening, up to and with its first quote, or with all its quotes for a raw string.
#[derive(Debug, PartialEq, Eq)]
struct Start {
    marks: usize,
    len: usize,
    form: Form,
    dollars: usize,
}

/// The string that starts at the start of `rest`, after the marks before it. A run of `$` and `@`
/// comes first, then a `"`. The starts are `"`, `@"`, `$"`, `$@"`, `@$"`, and a raw string with three
/// quotes or more, which may have `$` before them. The first place in the run where one of them fits
/// is the start, so `@$"` wins over a raw string with one `$` between the `@` and the quote, and
/// `@$$"""` is a mark and then a raw string. Each place is one look at a few bytes, so a long run
/// takes a time that grows with its length.
fn string_start(rest: &str) -> Option<Start> {
    let bytes = rest.as_bytes();
    let run = bytes
        .iter()
        .take_while(|&&b| b == b'$' || b == b'@')
        .count();
    if bytes.get(run) != Some(&b'"') {
        return None;
    }
    let quotes = bytes[run..].iter().take_while(|&&b| b == b'"').count();
    // The `$` just before the quotes. A raw string starts at the first of them.
    let tail = bytes[..run]
        .iter()
        .rev()
        .take_while(|&&b| b == b'$')
        .count();
    if run == 0 {
        return Some(if quotes >= 3 {
            Start {
                marks: 0,
                len: quotes,
                form: Form::Raw(quotes),
                dollars: 0,
            }
        } else {
            Start {
                marks: 0,
                len: 1,
                form: Form::Plain,
                dollars: 0,
            }
        });
    }
    for i in 0..run {
        let raw = tail > 0 && quotes >= 3 && i + tail == run;
        let form = &bytes[i..run];
        let start = if raw {
            Start {
                marks: i,
                len: tail + quotes,
                form: Form::Raw(quotes),
                dollars: tail,
            }
        } else if form == b"@" {
            Start {
                marks: i,
                len: 2,
                form: Form::Verbatim,
                dollars: 0,
            }
        } else if form == b"$" {
            Start {
                marks: i,
                len: 2,
                form: Form::Plain,
                dollars: 1,
            }
        } else if form == b"$@" || form == b"@$" {
            Start {
                marks: i,
                len: 3,
                form: Form::Verbatim,
                dollars: 1,
            }
        } else {
            continue;
        };
        return Some(start);
    }
    // The last byte of the run is `$` or `@`, and one of the places above fits it, so this is not
    // reached. It is kept as no string, rather than a panic.
    None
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

/// Cuts the code of a file into tokens. A comment gives none. A character gives an `Other` token,
/// and a string gives a `Str` token when it is at the top of the code. A part that does not end is
/// the wrong line.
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
        &src[self.pos..]
    }

    /// Moves `pos` on by `n` bytes, and counts the `\n` that it passes.
    fn go(&mut self, n: usize) {
        let to = self.pos + n;
        self.line += self.src.as_bytes()[self.pos..to]
            .iter()
            .filter(|&&b| b == b'\n')
            .count();
        self.pos = to;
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
        let before = &self.src[..self.pos];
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
        let next = next_char(rest, c);
        if let Some(&Frame::Hole { depth, string }) = self.stack.last() {
            let top = self.stack.len() - 1;
            let frame = match c {
                // The format starts at the first `:` that is not in brackets, as in `{x:HH}`.
                ':' if depth == 0 => Frame::Format(string),
                '}' if depth == 0 => {
                    self.stack.pop();
                    self.go(1);
                    return Ok(());
                }
                '(' | '[' | '{' => Frame::Hole {
                    depth: depth + 1,
                    string,
                },
                ')' | ']' | '}' => Frame::Hole {
                    depth: depth.saturating_sub(1),
                    string,
                },
                _ => return self.code_other(c, rest, next),
            };
            self.stack[top] = frame;
            self.go(1);
            return Ok(());
        }
        self.code_other(c, rest, next)
    }

    /// Reads a character of code that the brackets of a hole do not decide.
    fn code_other(&mut self, c: char, rest: &'a str, next: Option<char>) -> Result<(), Fault> {
        let hole = matches!(self.stack.last(), Some(Frame::Hole { .. }));
        if c.is_whitespace() {
            self.go(c.len_utf8());
        } else if (c == '#' && !hole && self.starts_line()) || (c == '/' && next == Some('/')) {
            let end = rest.find(is_line_end).unwrap_or(rest.len());
            self.go(end);
        } else if c == '/' && next == Some('*') {
            let end = rest[2..]
                .find("*/")
                .ok_or_else(|| self.fail(self.line, COMMENT))?;
            self.go(end + 4);
        } else if let Some(start) = string_start(rest) {
            if start.marks > 0 {
                self.emit(Tok::Other);
                self.go(start.marks);
            }
            let from = self.pos + start.len;
            let line = self.line;
            self.stack.push(Frame::Text(OpenString {
                form: start.form,
                dollars: start.dollars,
                from,
                line,
            }));
            self.go(start.len);
        } else if c == '\'' {
            let len = char_len(rest).ok_or_else(|| self.fail(self.line, CHARACTER))?;
            self.emit(Tok::Other);
            self.go(len);
        } else if is_word(c) || (c == '@' && next.is_some_and(is_word)) {
            let start = usize::from(c == '@');
            let len = start
                + rest[start..]
                    .find(|ch| !is_word(ch))
                    .unwrap_or(rest.len() - start);
            self.emit(Tok::Word(&rest[..len]));
            self.go(len);
        } else if c == '$' || c == '@' {
            // No string starts in this run of `$` and `@`, so the whole run is marks.
            let len = rest.find(|ch| ch != '$' && ch != '@').unwrap_or(rest.len());
            self.emit(Tok::Other);
            self.go(len);
        } else if c == ':' && next == Some(':') {
            self.emit(Tok::Colons);
            self.go(2);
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
            self.go(c.len_utf8());
        }
        Ok(())
    }

    /// Reads a character of the text of a string `s`. A `{` starts a hole when the string has a `$`.
    fn text(&mut self, s: OpenString, c: char) -> Result<(), Fault> {
        let rest = self.rest();
        let next = next_char(rest, c);
        match (s.form, c) {
            (Form::Raw(quotes), '"') => {
                let n = run(rest, b'"');
                if n >= quotes {
                    self.close(s, n);
                } else {
                    self.go(n);
                }
            }
            (Form::Raw(_), '{') if s.dollars > 0 => {
                let n = run(rest, b'{');
                if n >= s.dollars {
                    self.hole(s, n);
                } else {
                    self.go(n);
                }
            }
            (Form::Verbatim, '"') if next == Some('"') => self.go(2),
            (Form::Plain | Form::Verbatim, '"') => self.close(s, 1),
            (Form::Plain, '\\') => match next {
                Some(escaped) if !is_line_end(escaped) => self.go(1 + escaped.len_utf8()),
                _ => return Err(self.fail(self.line, STRING)),
            },
            (Form::Plain, _) if is_line_end(c) => return Err(self.fail(self.line, STRING)),
            (_, '{') if s.dollars > 0 => {
                if next == Some('{') {
                    self.go(2);
                } else {
                    self.hole(s, 1);
                }
            }
            _ => self.go(c.len_utf8()),
        }
        Ok(())
    }

    /// Closes the string `s` at `pos`, and goes on past its `n` bytes of quotes. A string at the top
    /// of the code gives its token: its text when it is a plain string with no `$` and no backslash.
    fn close(&mut self, s: OpenString, n: usize) {
        let plain = s.form == Form::Plain && s.dollars == 0;
        let text = if plain {
            let text = &self.src[s.from..self.pos];
            (!text.contains('\\')).then_some(text)
        } else {
            None
        };
        self.stack.pop();
        if self.stack.is_empty() {
            self.out.push((Tok::Str(text), s.line));
        }
        self.go(n);
    }

    /// Starts a hole of the string `s`, and goes on past its `n` bytes of `{`.
    fn hole(&mut self, s: OpenString, n: usize) {
        self.stack.push(Frame::Hole {
            depth: 0,
            string: s,
        });
        self.go(n);
    }

    /// Reads a character of the format of a hole: the text up to its `}`.
    fn format(&mut self, s: OpenString, c: char) -> Result<(), Fault> {
        let plain = s.form == Form::Plain;
        let next = next_char(self.rest(), c);
        match c {
            '}' => {
                self.stack.pop();
                self.go(1);
            }
            '\\' if plain => match next {
                Some(escaped) if !is_line_end(escaped) => self.go(1 + escaped.len_utf8()),
                _ => return Err(self.fail(self.line, STRING)),
            },
            _ if plain && is_line_end(c) => return Err(self.fail(self.line, STRING)),
            _ => self.go(c.len_utf8()),
        }
        Ok(())
    }
}

/// What is settled about the constants of one name, over all files. A name with two strings and a
/// name with a constant that has no clear string are wrong for every tag, and the second one wins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Settled<'a> {
    /// Every constant of this name has this one plain string.
    Text(&'a str),
    /// Two constants of this name have different strings.
    Two,
    /// A constant of this name has no clear string.
    Unclear,
}

/// Merges what one constant says into what is settled about its name. The merge does not depend on
/// the order of the constants.
fn settle<'a>(kept: Settled<'a>, new: Settled<'a>) -> Settled<'a> {
    match (kept, new) {
        (Settled::Unclear, _) | (_, Settled::Unclear) => Settled::Unclear,
        (Settled::Two, _) | (_, Settled::Two) => Settled::Two,
        (Settled::Text(a), Settled::Text(b)) if a == b => Settled::Text(a),
        _ => Settled::Two,
    }
}

/// The settled state of the constants of all files, by name.
type Constants<'a> = HashMap<&'a str, Settled<'a>>;

/// Adds one constant named `name`, with what it says, to the constants.
fn add_constant<'a>(found: &mut Constants<'a>, name: &'a str, says: Settled<'a>) {
    found
        .entry(name)
        .and_modify(|kept| *kept = settle(*kept, says))
        .or_insert(says);
}

/// Reads the declaration of constants whose names begin at `at`, which is the token after
/// `const string`. It takes `Name = "text"`, and each further `, Name = "text"`, up to the `;`. A
/// value that is no plain string makes its name unclear, and skips to the `;`. It gives the index to
/// go on from.
fn declaration<'a>(tokens: &[Token<'a>], mut at: usize, found: &mut Constants<'a>) -> usize {
    loop {
        let (Some(&(Tok::Word(name), _)), Some(&(Tok::Equals, _))) =
            (tokens.get(at), tokens.get(at + 1))
        else {
            return at;
        };
        let value = tokens.get(at + 2).map(|t| t.0);
        let after = tokens.get(at + 3).map(|t| t.0);
        match (value, after) {
            (Some(Tok::Str(Some(text))), Some(Tok::Comma)) => {
                add_constant(found, name, Settled::Text(text));
                at += 4;
            }
            (Some(Tok::Str(Some(text))), Some(Tok::Semi)) => {
                add_constant(found, name, Settled::Text(text));
                return at + 4;
            }
            _ => {
                add_constant(found, name, Settled::Unclear);
                let rest = &tokens[(at + 2).min(tokens.len())..];
                return match rest.iter().position(|t| t.0 == Tok::Semi) {
                    Some(p) => at + 2 + p + 1,
                    None => tokens.len(),
                };
            }
        }
    }
}

/// Adds the constants of the tokens of one file to `found`.
fn constants<'a>(tokens: &[Token<'a>], found: &mut Constants<'a>) {
    let mut i = 0;
    while i + 1 < tokens.len() {
        if tokens[i].0 == Tok::Word("const") && tokens[i + 1].0 == Tok::Word("string") {
            i = declaration(tokens, i + 2, found);
        } else {
            i += 1;
        }
    }
}

/// What a tag names: a plain string, or the last word of a dotted name of a constant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arg<'a> {
    /// A plain string with no backslash, such as `"RQ-one-door"`.
    Text(&'a str),
    /// The last word of a dotted name, such as `OneDoor` in `Rq.OneDoor`.
    Name(&'a str),
}

/// The argument of a tag: the tokens after its name, when they are `(`, the argument and `)`.
fn tag_arg<'a>(form: &[Token<'a>]) -> Option<Arg<'a>> {
    let [(Tok::LParen, _), inner @ .., (Tok::RParen, _)] = form else {
        return None;
    };
    match inner {
        [(Tok::Str(Some(text)), _)] => Some(Arg::Text(text)),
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

/// The state of the reading of the tags of one file: the tags that wait for their method, and the
/// tests found.
struct Tagger<'a, 'c> {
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

impl<'a> Tagger<'a, '_> {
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
                    self.attribute(&body[from..j], method);
                    from = j + 1;
                }
                _ => {}
            }
        }
        self.attribute(&body[from..], method);
        self.group_open = true;
    }

    /// Reads one attribute. Its name can make the method a test, and a tag in it joins the group.
    /// An attribute with no name, such as one that starts with `::`, is no tag and no mistake.
    fn attribute(&mut self, attr: &[Token<'a>], method: bool) {
        let Some(&(Tok::Word(first), line)) = attr.first() else {
            return;
        };
        let mut last: &'a str = first;
        let mut k = 1;
        while let (Some(&(Tok::Dot | Tok::Colons, _)), Some(&(Tok::Word(word), _))) =
            (attr.get(k), attr.get(k + 1))
        {
            last = word;
            k += 2;
        }
        let stem = last.strip_suffix("Attribute").unwrap_or(last);
        if method && TEST_ENDINGS.iter().any(|end| stem.ends_with(end)) {
            self.group_test = true;
        }
        if !matches!(last, "Requirement" | "RequirementAttribute") {
            return;
        }
        match tag_arg(&attr[k..]) {
            None => self.fault(line, TAG_FORM),
            Some(Arg::Text(id)) => self.tag(line, id, method, NOT_AN_ID),
            Some(Arg::Name(name)) => match self.constant(name) {
                Ok(id) => self.tag(line, id, method, CONSTANT_NOT_AN_ID),
                Err(reason) => self.fault(line, reason),
            },
        }
    }

    /// Reads a tag with the id `id` on `line`. It waits for its method, unless it is wrong: then
    /// `not_id` says why, when the id is no requirement of the list.
    fn tag(&mut self, line: usize, id: &'a str, method: bool, not_id: &'static str) {
        if !self.ids.contains(id) {
            self.fault(line, not_id);
        } else if !method {
            self.fault(line, NO_TEST);
        } else {
            self.pending.push((line, id));
        }
    }

    /// The string of the constant `name`, when it is settled as one clear string.
    fn constant(&self, name: &str) -> Result<&'a str, &'static str> {
        match self.consts.get(name) {
            None => Err(NO_CONSTANT),
            Some(Settled::Text(id)) => Ok(*id),
            Some(Settled::Unclear) => Err(UNCLEAR),
            Some(Settled::Two) => Err(TWO_STRINGS),
        }
    }

    /// Ends the open group at the token `start`. The code from there is the method of its tags,
    /// when it has a `(` after at least one word, and no word that makes a class. It gives the index
    /// to go on from.
    fn method(&mut self, tokens: &[Token<'a>], start: usize) -> usize {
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

/// Reads the tags of one file against the ids and the constants: the tags, and the methods that
/// they belong to. It gives the tests with their ids, or the first wrong line.
fn read_tags<'a>(
    tokens: &[Token<'a>],
    ids: &HashSet<&str>,
    consts: &Constants<'a>,
) -> Result<TaggedTests, Fault> {
    let mut t = Tagger {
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
                t.fault(line, SECTION);
                break;
            };
            t.section(&tokens[i + 1..end]);
            last_close = Some(end);
            i = end + 1;
        } else if t.group_open {
            i = t.method(tokens, i);
        } else {
            i += 1;
        }
    }
    t.method(tokens, tokens.len());
    match t.fault {
        Some(fault) => Err(fault),
        None => Ok(t.found),
    }
}

/// Reads the tests of all files of a list, given as their texts. For each text it gives the line
/// of each test with each id that its tags name, or the first wrong line. The result has one answer
/// for each text, in the same order. The constants of all files that can be lexed are known to the
/// tags of all files.
pub fn tagged_tests(texts: &[&str], ids: &HashSet<&str>) -> Vec<Result<TaggedTests, Refusal>> {
    let lexed: Vec<Result<Vec<Token<'_>>, Fault>> = texts.iter().map(|&text| lex(text)).collect();
    let mut consts = Constants::new();
    for tokens in lexed.iter().filter_map(|r| r.as_ref().ok()) {
        constants(tokens, &mut consts);
    }
    lexed
        .iter()
        .map(|r| match r {
            Ok(tokens) => read_tags(tokens, ids, &consts),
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

    /// The tests of the first of the files, with the constants of all of them.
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
    fn the_first_wrong_line_is_the_lowest_one_not_the_first_one_found() {
        // The tag on line 1 has no method, and that is found only when line 3 is read. The tag on
        // line 2 is found at once, so the lowest number must win over the order of the reading.
        let text = "[Requirement(\"RQ-one-door\")]\n[Requirement(\"RQ-no-door\")]\nvoid A() { }\n";
        assert_eq!(read(text), Err((1, NO_TEST)));
        let two = "[Requirement(\"RQ-no-door\")]\n[Fact, Requirement]\nvoid A() { }\n";
        assert_eq!(read(two), Err((1, NOT_AN_ID)));
    }

    #[test]
    fn a_lexing_error_wins_over_a_wrong_tag_before_it() {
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
    fn a_name_with_a_colon_prefix_has_no_name_and_no_tag() {
        let text = "[Fact, ::Requirement(\"RQ-one-door\")]\nvoid A() { }\n";
        assert_eq!(read(text), Ok(vec![]));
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
    fn a_constant_string_that_is_no_id_names_the_constant() {
        let rq = "const string OneDoor = \"RQ-other\";\n";
        let test = "[Fact, Requirement(OneDoor)]\nvoid A() { }\n";
        assert_eq!(read_all(&[test, rq]), Err((1, CONSTANT_NOT_AN_ID)));
    }

    #[test]
    fn the_settled_constant_does_not_depend_on_the_order_of_the_files() {
        let test = "[Fact, Requirement(OneDoor)]\nvoid A() { }\n";
        let clear = "const string OneDoor = \"RQ-one-door\";\n";
        let unclear = "const string OneDoor = \"RQ-one-door\" + \"\";\n";
        let other = "const string OneDoor = \"RQ-back-door\";\n";
        assert_eq!(read_all(&[test, clear, unclear]), Err((1, UNCLEAR)));
        assert_eq!(read_all(&[test, unclear, clear]), Err((1, UNCLEAR)));
        assert_eq!(read_all(&[test, clear, other]), Err((1, TWO_STRINGS)));
        assert_eq!(read_all(&[test, other, clear]), Err((1, TWO_STRINGS)));
        assert_eq!(read_all(&[test, other, unclear]), Err((1, UNCLEAR)));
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
        let other = "[Fact, @Requirement(\"RQ-one-door\")]\npublic void A() { }\n";
        assert_eq!(read(other), Ok(vec![]));
        let at = "[Fact]\n[Requirement(\"RQ-one-door\")]\npublic void @class() { }\n";
        assert_eq!(read(at), Ok(vec![(3, ONE.to_string())]));
    }

    #[test]
    fn names_of_test_attributes_are_read_by_their_last_word() {
        for name in [
            "Xunit.Fact",
            "WindowsFact",
            "FactAttribute",
            "Fact",
            "global::Xunit.Fact",
            "Test",
            "TestCase(1)",
        ] {
            let text = format!("[{name}, Requirement(\"RQ-one-door\")]\nvoid A() {{ }}\n");
            assert_eq!(read(&text), Ok(vec![(2, ONE.to_string())]), "{name}");
        }
        for name in ["Property", "FactAttributeAttribute", "Factory", "Testing"] {
            let text = format!("[{name}, Requirement(\"RQ-one-door\")]\nvoid A() {{ }}\n");
            assert_eq!(read(&text), Err((1, NO_TEST)), "{name}");
        }
        let short = "[Fact, RequirementAttribute(\"RQ-one-door\")]\nvoid A() { }\n";
        assert_eq!(read(short), Ok(vec![(2, ONE.to_string())]));
        let dotted = "[Fact, Xunit.Requirement(\"RQ-one-door\")]\nvoid A() { }\n";
        assert_eq!(read(dotted), Ok(vec![(2, ONE.to_string())]));
    }

    #[test]
    fn strings_with_braces_quotes_and_backslashes_end_where_they_should() {
        // A `{{` is a pair in an interpolated string, so the quote after it ends the string.
        let braces = "string S = $\"{{\";\n[Fact, Requirement(\"RQ-one-door\")]\nvoid A() { }\n";
        assert_eq!(read(braces), Ok(vec![(3, ONE.to_string())]));
        // A `""` is a pair in a verbatim string.
        let pair = "string S = @\"a\"\"b\";\n[Fact, Requirement(\"RQ-one-door\")]\nvoid A() { }\n";
        assert_eq!(read(pair), Ok(vec![(3, ONE.to_string())]));
        // A `\` at the end of a verbatim string is no escape, so the quote after it ends the string.
        let backslash =
            "string S = @\"a\\\";\n[Fact, Requirement(\"RQ-one-door\")]\nvoid A() { }\n";
        assert_eq!(read(backslash), Ok(vec![(3, ONE.to_string())]));
    }

    #[test]
    fn a_hash_is_a_line_only_when_it_is_first_on_its_line() {
        assert_eq!(read("# it's\n"), Ok(vec![]));
        assert_eq!(read("x = 1; # it's\n"), Err((1, CHARACTER)));
    }

    #[test]
    fn a_record_a_struct_a_delegate_and_a_property_are_no_test() {
        let record = "[Fact, Requirement(\"RQ-one-door\")]\nrecord R() { }\n";
        assert_eq!(read(record), Err((1, NO_TEST)));
        let st = "[Fact, Requirement(\"RQ-one-door\")]\nstruct S() { }\n";
        assert_eq!(read(st), Err((1, NO_TEST)));
        let delegate = "[Fact, Requirement(\"RQ-one-door\")]\ndelegate void D();\n";
        assert_eq!(read(delegate), Err((1, NO_TEST)));
        let property = "[Fact, Requirement(\"RQ-one-door\")]\npublic int P = Compute();\n";
        assert_eq!(read(property), Err((1, NO_TEST)));
        let arrow = "[Fact, Requirement(\"RQ-one-door\")]\npublic int P => Compute();\n";
        assert_eq!(read(arrow), Err((1, NO_TEST)));
        let method = "[Fact, Requirement(\"RQ-one-door\")]\npublic int M() => 1;\n";
        assert_eq!(read(method), Ok(vec![(2, ONE.to_string())]));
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
    fn the_start_of_a_string_is_the_first_place_that_fits() {
        use Form::{Plain, Raw, Verbatim};
        // Each row: the text, the marks before the start, the length of the start with its quotes,
        // the form, and the number of `$`.
        let table = [
            ("\"", 0, 1, Plain, 0),
            ("\"\"", 0, 1, Plain, 0),
            ("\"\"\"", 0, 3, Raw(3), 0),
            ("\"\"\"\"", 0, 4, Raw(4), 0),
            ("$\"", 0, 2, Plain, 1),
            ("$\"\"", 0, 2, Plain, 1),
            ("$\"\"\"", 0, 4, Raw(3), 1),
            ("$$\"\"\"", 0, 5, Raw(3), 2),
            ("$$\"", 1, 2, Plain, 1),
            ("@\"", 0, 2, Verbatim, 0),
            ("@\"\"\"", 0, 2, Verbatim, 0),
            ("@@\"", 1, 2, Verbatim, 0),
            ("@$\"", 0, 3, Verbatim, 1),
            ("@$\"\"\"", 0, 3, Verbatim, 1),
            ("@$$\"\"\"", 1, 5, Raw(3), 2),
            ("$@\"", 0, 3, Verbatim, 1),
            ("$@\"\"\"", 0, 3, Verbatim, 1),
            ("$$@\"", 1, 3, Verbatim, 1),
            ("$@$\"", 1, 3, Verbatim, 1),
            ("@$@\"", 1, 3, Verbatim, 1),
        ];
        for (text, marks, len, form, dollars) in table {
            let want = Start {
                marks,
                len,
                form,
                dollars,
            };
            assert_eq!(string_start(text), Some(want), "{text}");
        }
        assert_eq!(string_start("$x\""), None, "a mark before no quote");
    }

    #[test]
    fn a_verbatim_string_with_one_dollar_and_quotes_is_not_raw() {
        let text = "string S = @$\"\"\"front\"\" door {1}\";\n[Fact, Requirement(\"RQ-one-door\")]\nvoid A() { }\n";
        assert_eq!(read(text), Ok(vec![(3, ONE.to_string())]));
    }

    #[test]
    fn long_texts_of_one_mark_are_read_in_one_pass() {
        assert_eq!(read(&"$".repeat(300_000)), Ok(vec![]));
        assert_eq!(read(&"$@".repeat(300_000)), Ok(vec![]));
        assert_eq!(read(&"[".repeat(300_000)), Err((1, SECTION)));
        assert_eq!(read(&"\"".repeat(300_001)), Err((1, STRING)));
        assert_eq!(read(&"$\"{".repeat(100_000)), Err((1, STRING)));
        assert_eq!(read(&"{[".repeat(300_000)), Err((1, SECTION)));
        // Each `$"{` opens a string and a hole, and each `}"` closes them again.
        let holes = "$\"{".repeat(100_000) + &"}\"".repeat(100_000);
        assert_eq!(read(&holes), Ok(vec![]));
    }

    #[test]
    fn many_constants_and_many_tags_in_two_files_are_read_in_time() {
        // Each tag asks for the same name, so the settled state of that name is read each time.
        let consts = "const string A = \"RQ-one-door\";\n".repeat(43_000);
        let tags = "[Fact, Requirement(A)]\nvoid A() { }\n".repeat(29_000);
        let found = read_all(&[tags.as_str(), consts.as_str()]);
        assert_eq!(found.map(|v| v.len()), Ok(29_000));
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
