//! Reads the code of a file of Python as far as chips needs it: each statement, with its words,
//! marks and strings, and its indentation. The text of a string is not code, but a string with an
//! `f` before it can have code in its holes, and that code is read too. The file is read once, from
//! the first character to the last, with a list of the frames that are open, and not with a call
//! for each hole, so a deep file cannot overflow the stack.

use chips_core::Refusal;

/// The reason for a string that does not end.
pub(crate) const STRING: &str = "a string does not end on its line, or before its quote";

/// The prefixes before a string that makes it a string with holes.
const FORMAT_PREFIXES: [&str; 6] = ["f", "t", "fr", "rf", "tr", "rt"];

/// One part of a statement, as chips reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind<'a> {
    /// A word: letters, digits, `_` and each character from U+0080 on.
    Word(&'a str),
    /// A string at the top of the code, with its text between the quotes. `tag_form` is true for a
    /// short string with no prefix and no `\`, which is the only form that a tag can have.
    Str { text: &'a str, tag_form: bool },
    /// Any other mark, such as `@` or `(`.
    Ch(char),
}

/// A part of a statement and the line where it starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Token<'a> {
    /// What the part is.
    pub kind: Kind<'a>,
    /// The number of its line, from 1. Only a `\n` counts as the end of a line here.
    pub line: usize,
}

/// A frame that is open while a string with holes is read. A text frame is the text of a string
/// with an `f` before it. A hole frame is the code between `{` and `}`, and after its `:` the format.
#[derive(Clone, Copy, Debug)]
struct Frame {
    /// True for a hole, false for the text of a string.
    hole: bool,
    /// The quote of the string, for a text frame.
    quote: u8,
    /// True when the string of this frame has three quotes.
    long: bool,
    /// The number of brackets open in the code of a hole.
    depth: usize,
    /// True once the hole has its `:`, so that it reads a format.
    format: bool,
}

impl Frame {
    /// The text of a string with holes.
    fn text(quote: u8, long: bool) -> Frame {
        Frame {
            hole: false,
            quote,
            long,
            depth: 0,
            format: false,
        }
    }

    /// A hole in a string, where `long` is the string's.
    fn hole(long: bool) -> Frame {
        Frame {
            hole: true,
            quote: 0,
            long,
            depth: 0,
            format: false,
        }
    }
}

/// Where the reader is, and what it has read so far.
struct Lexer<'a> {
    /// The text of the file.
    text: &'a str,
    /// The bytes of the text.
    b: &'a [u8],
    /// The place of each `\n`, in order. The line of a place is one more than the `\n`s before it.
    newlines: Vec<usize>,
    /// The place of the next byte to read.
    pos: usize,
    /// The frames open in strings with holes. The last one is the innermost.
    frames: Vec<Frame>,
    /// The place of each bracket that is open in the code, in order.
    brackets: Vec<usize>,
    /// The tokens of the statement that is read.
    stmt: Vec<Token<'a>>,
    /// The indentation of the statement that is read.
    indent: usize,
    /// The place where the lines of the statement start: the line after the last statement.
    chain: usize,
    /// The line where the string that is read starts. A mistake in a string with holes is on this
    /// line, because the whole string does not end.
    string_line: usize,
}

/// Reads the code of `text` and gives each statement to `each`, with its indentation. A statement
/// is a line of code at the top, or lines joined by a `\` or by brackets. A statement with no
/// token, such as an empty line or a comment, is not given.
///
/// It gives the line of the first bracket that is still open at the end, or `None`.
///
/// # Errors
///
/// The refusal for the first string that does not end, with the line where its outer string starts.
/// The statements before it are given already.
pub(crate) fn scan<'a>(
    text: &'a str,
    each: &mut dyn FnMut(&[Token<'a>], usize),
) -> Result<Option<usize>, Refusal> {
    let newlines = text
        .bytes()
        .enumerate()
        .filter(|&(_, c)| c == b'\n')
        .map(|(i, _)| i)
        .collect();
    let mut lx = Lexer {
        text,
        b: text.as_bytes(),
        newlines,
        pos: 0,
        frames: Vec::new(),
        brackets: Vec::new(),
        stmt: Vec::new(),
        indent: 0,
        chain: 0,
        string_line: 1,
    };
    while lx.pos < lx.b.len() {
        match lx.frames.last().copied() {
            Some(frame) => lx.in_frame(frame)?,
            None => lx.in_code(each)?,
        }
    }
    if !lx.frames.is_empty() {
        return Err(lx.string_refusal());
    }
    lx.flush(each);
    Ok(lx.brackets.first().map(|&at| lx.line_of(at)))
}

/// Whether a byte is part of a word: a letter, a digit, `_`, or a byte of a character from U+0080.
fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80
}

/// The number of bytes of the line end at `i`: 2 for `\r\n`, 1 for `\n` or `\r`, and 0 for no line
/// end.
fn line_end_len(b: &[u8], i: usize) -> usize {
    match b.get(i) {
        Some(b'\n') => 1,
        Some(b'\r') => {
            if b.get(i + 1) == Some(&b'\n') {
                2
            } else {
                1
            }
        }
        _ => 0,
    }
}

/// The place after the character at `i`. A `\r\n` is one character, and a character of more than
/// one byte is skipped in full.
fn after_char(b: &[u8], i: usize) -> usize {
    let next = if b[i] == b'\r' && b.get(i + 1) == Some(&b'\n') {
        i + 2
    } else {
        i + match b[i] {
            0..=0x7F => 1,
            0xC0..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xFF => 4,
            _ => 1,
        }
    };
    next.min(b.len())
}

/// Whether the three bytes from `i` are the same quote.
fn is_triple(b: &[u8], i: usize) -> bool {
    i + 2 < b.len() && b[i + 1] == b[i] && b[i + 2] == b[i]
}

/// The place of the first byte of the line that holds `at`.
fn line_start(b: &[u8], at: usize) -> usize {
    let mut s = at;
    while s > 0 && !matches!(b[s - 1], b'\n' | b'\r') {
        s -= 1;
    }
    s
}

/// The place after the line end that comes at or after `from`, or the end of the text.
fn next_line(b: &[u8], from: usize) -> usize {
    match b[from..].iter().position(|&c| c == b'\n' || c == b'\r') {
        Some(p) => from + p + line_end_len(b, from + p),
        None => b.len(),
    }
}

/// The indentation of the line that starts at `from`: a space adds 1, a tab goes on to the next
/// number that 8 divides, and a form feed sets it back to 0.
fn width(b: &[u8], from: usize) -> usize {
    let mut w = 0;
    for &c in b.get(from..).unwrap_or_default() {
        match c {
            b' ' => w += 1,
            b'\t' => w = (w / 8 + 1) * 8,
            0x0C => w = 0,
            _ => break,
        }
    }
    w
}

impl<'a> Lexer<'a> {
    /// The line of the place `at`.
    fn line_of(&self, at: usize) -> usize {
        self.newlines.partition_point(|&n| n < at) + 1
    }

    /// The refusal for the string that does not end. It names the line of the outer string.
    fn string_refusal(&self) -> Refusal {
        Refusal::Line {
            line: self.string_line,
            reason: STRING,
        }
    }

    /// Gives the statement that is read to `each`, and starts the next one.
    fn flush(&mut self, each: &mut dyn FnMut(&[Token<'a>], usize)) {
        if !self.stmt.is_empty() {
            each(&self.stmt, self.indent);
            self.stmt.clear();
        }
    }

    /// Adds a token to the statement at `at`. The first token sets the indentation.
    fn push(&mut self, kind: Kind<'a>, at: usize) {
        if self.stmt.is_empty() {
            self.indent = self.indent_at(at);
        }
        let line = self.line_of(at);
        self.stmt.push(Token { kind, line });
    }

    /// The indentation of the statement whose first token is at `at`. The lines from the start of
    /// the statement to `at` are joined by a `\`, and the first of them with a width that is not 0
    /// gives it.
    fn indent_at(&self, at: usize) -> usize {
        let own = line_start(self.b, at);
        let mut start = self.chain;
        loop {
            let w = width(self.b, start);
            if w > 0 {
                return w;
            }
            if start >= own {
                return 0;
            }
            start = next_line(self.b, start);
        }
    }

    /// The place of the first byte of the word that ends at `at`.
    fn word_start(&self, at: usize) -> usize {
        let mut s = at;
        while s > 0 && is_word(self.b[s - 1]) {
            s -= 1;
        }
        s
    }

    /// The place after the word that starts at `i`.
    fn word_end(&self, i: usize) -> usize {
        let mut j = i;
        while j < self.b.len() && is_word(self.b[j]) {
            j += 1;
        }
        j
    }

    /// The place of the next `\n` or `\r` at or after `i`, or the end of the text.
    fn line_end_from(&self, i: usize) -> usize {
        self.b[i..]
            .iter()
            .position(|&c| c == b'\n' || c == b'\r')
            .map_or(self.b.len(), |p| i + p)
    }

    /// Reads one byte of code at the top of the file.
    fn in_code(&mut self, each: &mut dyn FnMut(&[Token<'a>], usize)) -> Result<(), Refusal> {
        let (i, b, text) = (self.pos, self.b, self.text);
        let c = b[i];
        match c {
            b' ' | b'\t' | 0x0C => self.pos += 1,
            b'\n' | b'\r' => {
                self.pos += line_end_len(b, i);
                if self.brackets.is_empty() {
                    self.flush(each);
                    self.chain = self.pos;
                }
            }
            b'\\' => {
                let n = line_end_len(b, i + 1);
                if n > 0 {
                    self.pos += 1 + n;
                } else {
                    self.push(Kind::Ch('\\'), i);
                    self.pos += 1;
                }
            }
            b'#' => self.pos = self.line_end_from(i),
            b'"' | b'\'' => self.start_string(i)?,
            _ if is_word(c) => {
                let end = self.word_end(i);
                self.push(Kind::Word(&text[i..end]), i);
                self.pos = end;
            }
            _ => {
                match c {
                    b'(' | b'[' | b'{' => self.brackets.push(i),
                    b')' | b']' | b'}' => {
                        self.brackets.pop();
                    }
                    _ => {}
                }
                self.push(Kind::Ch(c as char), i);
                self.pos += 1;
            }
        }
        Ok(())
    }

    /// Reads one byte of the innermost open frame.
    fn in_frame(&mut self, f: Frame) -> Result<(), Refusal> {
        if !f.hole {
            self.text_step(f)
        } else if f.format {
            self.format_step(f)
        } else {
            self.code_step(f)
        }
    }

    /// Reads one byte of the text of a string with holes.
    fn text_step(&mut self, f: Frame) -> Result<(), Refusal> {
        let (i, b) = (self.pos, self.b);
        let next = b.get(i + 1).copied();
        match b[i] {
            b'\\' => match next {
                Some(b'{' | b'}') => self.pos = i + 1,
                Some(_) => self.pos = after_char(b, i + 1),
                None => return Err(self.string_refusal()),
            },
            c if c == f.quote && (!f.long || is_triple(b, i)) => {
                self.pos = i + if f.long { 3 } else { 1 };
                self.frames.pop();
            }
            b'\n' | b'\r' if !f.long => return Err(self.string_refusal()),
            b'\n' | b'\r' => self.pos = i + line_end_len(b, i),
            b'{' if next == Some(b'{') => self.pos = i + 2,
            b'{' => {
                self.pos = i + 1;
                self.frames.push(Frame::hole(f.long));
            }
            _ => self.pos = i + 1,
        }
        Ok(())
    }

    /// Reads one byte of the code of a hole. The hole ends at a `}` that has no `{`, `(` or `[`
    /// open before it in the hole. A `:` with none open starts the format.
    fn code_step(&mut self, f: Frame) -> Result<(), Refusal> {
        let (i, b) = (self.pos, self.b);
        let top = self.frames.len() - 1;
        match b[i] {
            b'}' => {
                if f.depth == 0 {
                    self.frames.pop();
                } else {
                    self.frames[top].depth -= 1;
                }
                self.pos = i + 1;
            }
            b'{' | b'(' | b'[' => {
                self.frames[top].depth += 1;
                self.pos = i + 1;
            }
            b')' | b']' => {
                if f.depth > 0 {
                    self.frames[top].depth -= 1;
                }
                self.pos = i + 1;
            }
            b':' if f.depth == 0 => {
                self.frames[top].format = true;
                self.pos = i + 1;
            }
            b'#' => self.pos = self.line_end_from(i),
            b'"' | b'\'' => self.start_string(i)?,
            _ => self.pos = i + 1,
        }
        Ok(())
    }

    /// Reads one byte of the format of a hole. A `{` starts a hole, also `{{`, and the `}` of the
    /// hole ends the format. A short string cannot go on to the next line in its format.
    fn format_step(&mut self, f: Frame) -> Result<(), Refusal> {
        let (i, b) = (self.pos, self.b);
        let next = b.get(i + 1).copied();
        match b[i] {
            b'\\' => match next {
                Some(b'{' | b'}') => self.pos = i + 1,
                Some(_) => self.pos = after_char(b, i + 1),
                None => return Err(self.string_refusal()),
            },
            b'}' => {
                self.frames.pop();
                self.pos = i + 1;
            }
            b'{' => {
                self.frames.push(Frame::hole(f.long));
                self.pos = i + 1;
            }
            b'\n' | b'\r' if !f.long => return Err(self.string_refusal()),
            b'\n' | b'\r' => self.pos = i + line_end_len(b, i),
            _ => self.pos = i + 1,
        }
        Ok(())
    }

    /// Reads a string whose quote is at `at`. At the top of the file, the string is a token. A
    /// string with an `f` before it opens a text frame, and any other string is read to its end
    /// here. A string that does not end is refused, with the line of the outer string.
    fn start_string(&mut self, at: usize) -> Result<(), Refusal> {
        let top = self.frames.is_empty();
        let text: &'a str = self.text;
        let q = self.b[at];
        let long = is_triple(self.b, at);
        let body = at + if long { 3 } else { 1 };
        let prefix = &text[self.word_start(at)..at];
        let formatted = FORMAT_PREFIXES
            .iter()
            .any(|p| prefix.eq_ignore_ascii_case(p));
        if top {
            self.string_line = self.line_of(at);
        }
        if formatted {
            if top {
                self.push(
                    Kind::Str {
                        text: "",
                        tag_form: false,
                    },
                    at,
                );
            }
            self.frames.push(Frame::text(q, long));
            self.pos = body;
            return Ok(());
        }
        let Some(close) = self.plain_close(q, long, body) else {
            return Err(self.string_refusal());
        };
        if top {
            let inner = &text[body..close];
            let tag_form = !long && prefix.is_empty() && !inner.contains('\\');
            self.push(
                Kind::Str {
                    text: inner,
                    tag_form,
                },
                at,
            );
        }
        self.pos = close + if long { 3 } else { 1 };
        Ok(())
    }

    /// The place of the quote that closes a plain string whose text starts at `i`, or `None` when
    /// the string does not end. A short string ends on its line, and a long one can have line ends.
    fn plain_close(&self, q: u8, long: bool, mut i: usize) -> Option<usize> {
        let b = self.b;
        while i < b.len() {
            match b[i] {
                b'\\' => {
                    if i + 1 >= b.len() {
                        return None;
                    }
                    i = after_char(b, i + 1);
                }
                c if c == q && (!long || is_triple(b, i)) => return Some(i),
                b'\n' | b'\r' if !long => return None,
                _ => i += 1,
            }
        }
        None
    }
}
