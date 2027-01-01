//! Reads the code of a file of Python as far as chips needs it: each statement, with its words,
//! marks and strings, and its indentation. The code in the holes of a string with a prefix such as
//! `f` is read too, so that a quote in a hole does not end the string. The file is read once, from
//! the first byte to the last, with a list of the frames that are open. No call is made for each
//! hole, so a deep file cannot overflow the stack.

use chips_core::Refusal;

/// The reason for a string that does not end.
pub(crate) const STRING: &str = "a string does not end: a short string needs its quote on its line, a long string needs three quotes";

/// The reason for a bracket that does not end.
pub(crate) const BRACKET: &str = "a bracket does not end: add the closing bracket";

/// The prefixes before a string that has holes.
const FORMAT_PREFIXES: [&str; 6] = ["f", "t", "fr", "rf", "tr", "rt"];

/// One part of a statement, as chips reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind<'a> {
    /// A word: letters, digits, `_` and each byte of a character from U+0080 on.
    Word(&'a str),
    /// A string at the top of the code. `Some` holds the text between its quotes when the string
    /// has the form of a tag: one short string, with no prefix and no `\`. `None` for any other.
    Str(Option<&'a str>),
    /// Any other mark, such as `@` or `(`.
    Ch(char),
}

/// A part of a statement and the line where it starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Token<'a> {
    /// What the part is.
    pub kind: Kind<'a>,
    /// The number of its line, from 1. A line ends at a `\n` for this count only.
    pub line: usize,
}

/// A frame that is open while a string with holes is read.
#[derive(Clone, Copy, Debug)]
enum Frame {
    /// The text of a string with holes, with its quote. `long` is true for three quotes.
    Text { quote: u8, long: bool },
    /// The code of a hole. `depth` brackets are open in it.
    Code { long: bool, depth: usize },
    /// The format of a hole, after its `:`.
    Format { long: bool },
}

/// Where the reader is, and what it has read so far.
struct Lexer<'a> {
    /// The text of the file.
    text: &'a str,
    /// The bytes of the text.
    b: &'a [u8],
    /// The place of each `\n`, in order.
    lf_places: Vec<usize>,
    /// The place of the next byte to read.
    pos: usize,
    /// The frames open in strings with holes. The last one is the innermost.
    frames: Vec<Frame>,
    /// The place of each bracket that is open in the code, in order.
    brackets: Vec<usize>,
    /// The tokens of the statement that is read.
    stmt: Vec<Token<'a>>,
    /// The indentation of the statement that is read: the first width that is not 0 on its lines
    /// before its first token.
    indent: usize,
    /// The line where the string that is read starts. A mistake in a string with holes is on this
    /// line, because the outer string does not end.
    string_line: usize,
}

/// Reads the code of `text` and gives each statement to `each`, with its indentation. A statement
/// is a line of code, or lines joined by a `\` or by brackets. A line with no token, such as an
/// empty line or a comment, is no statement.
///
/// # Errors
///
/// The refusal for the first string that does not end, and then for the first bracket that does
/// not end at the end of the file. Each statement before them is given already.
pub(crate) fn scan<'a>(
    text: &'a str,
    each: &mut dyn FnMut(&[Token<'a>], usize),
) -> Result<(), Refusal> {
    let lf_places = text
        .bytes()
        .enumerate()
        .filter(|&(_, c)| c == b'\n')
        .map(|(i, _)| i)
        .collect();
    let mut lx = Lexer {
        text,
        b: text.as_bytes(),
        lf_places,
        pos: 0,
        frames: Vec::new(),
        brackets: Vec::new(),
        stmt: Vec::new(),
        indent: 0,
        string_line: 1,
    };
    lx.start_line();
    while lx.pos < lx.b.len() {
        match lx.frames.last().copied() {
            Some(frame) => lx.in_frame(frame)?,
            None => lx.in_code(each)?,
        }
    }
    if !lx.frames.is_empty() {
        return Err(lx.string_refusal());
    }
    lx.end_statement(each);
    match lx.brackets.first() {
        Some(&at) => Err(Refusal::Line {
            line: lx.line_of(at),
            reason: BRACKET,
        }),
        None => Ok(()),
    }
}

/// Whether a byte is part of a word: a letter, a digit, `_`, or a byte of a character from U+0080.
fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80
}

/// The number of bytes of the line end at `i`: 2 for `\r\n`, 1 for `\n` or `\r`, and 0 for none.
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

/// The place after a `\` at `i` and the part that it makes a pair with: one byte, or a `\r\n`.
fn after_escape(b: &[u8], i: usize) -> usize {
    if b.get(i + 1) == Some(&b'\r') && b.get(i + 2) == Some(&b'\n') {
        i + 3
    } else {
        i + 2
    }
}

/// Whether the three bytes from `i` are the same quote.
fn is_triple(b: &[u8], i: usize) -> bool {
    i + 2 < b.len() && b[i + 1] == b[i] && b[i + 2] == b[i]
}

impl<'a> Lexer<'a> {
    /// The line of the place `at`.
    fn line_of(&self, at: usize) -> usize {
        self.lf_places.partition_point(|&n| n < at) + 1
    }

    /// The refusal for a string that does not end. It names the line of the outer string.
    fn string_refusal(&self) -> Refusal {
        Refusal::Line {
            line: self.string_line,
            reason: STRING,
        }
    }

    /// Gives the statement that is read to `each`, and empties it.
    fn flush(&mut self, each: &mut dyn FnMut(&[Token<'a>], usize)) {
        if !self.stmt.is_empty() {
            each(&self.stmt, self.indent);
            self.stmt.clear();
        }
    }

    /// Ends the statement that is read, and starts the indentation of the next line.
    fn end_statement(&mut self, each: &mut dyn FnMut(&[Token<'a>], usize)) {
        self.flush(each);
        self.indent = 0;
        self.start_line();
    }

    /// Reads the width of the line that starts at the next byte, when no token of the statement is
    /// read yet. A space adds 1, a tab goes on to the next number that 8 divides, and a form feed
    /// sets the width back to 0. The first width that is not 0 is the indentation.
    fn start_line(&mut self) {
        if !self.stmt.is_empty() || self.indent != 0 {
            return;
        }
        let mut w = 0;
        for &c in &self.b[self.pos..] {
            match c {
                b' ' => w += 1,
                b'\t' => w = (w / 8 + 1) * 8,
                0x0C => w = 0,
                _ => break,
            }
        }
        self.indent = w;
    }

    /// Adds a token at `at` to the statement.
    fn push(&mut self, kind: Kind<'a>, at: usize) {
        let line = self.line_of(at);
        self.stmt.push(Token { kind, line });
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

    /// Reads the next part of the code at the top of the file: a space, a line end, a comment, a
    /// word, a string or a mark.
    fn in_code(&mut self, each: &mut dyn FnMut(&[Token<'a>], usize)) -> Result<(), Refusal> {
        let (i, b, text) = (self.pos, self.b, self.text);
        let c = b[i];
        match c {
            b' ' | b'\t' | 0x0C => self.pos += 1,
            b'\n' | b'\r' => {
                self.pos += line_end_len(b, i);
                if self.brackets.is_empty() {
                    self.end_statement(each);
                }
            }
            b'\\' => {
                let n = line_end_len(b, i + 1);
                if n > 0 {
                    // A `\` before a line end joins the next line to this statement.
                    self.pos += 1 + n;
                    self.start_line();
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

    /// Reads the next part of the innermost open frame.
    fn in_frame(&mut self, frame: Frame) -> Result<(), Refusal> {
        match frame {
            Frame::Text { quote, long } => self.text_step(quote, long),
            Frame::Code { long, depth } => self.code_step(long, depth),
            Frame::Format { long } => self.format_step(long),
        }
    }

    /// Replaces the innermost frame.
    fn set_top(&mut self, frame: Frame) {
        if let Some(top) = self.frames.last_mut() {
            *top = frame;
        }
    }

    /// Reads the text of a string with holes. A `{` starts a hole, but `{{` does not. A `\` pairs
    /// with the next part, but not with a `{` or a `}`: that `\` means nothing.
    fn text_step(&mut self, quote: u8, long: bool) -> Result<(), Refusal> {
        let (i, b) = (self.pos, self.b);
        let next = b.get(i + 1).copied();
        match b[i] {
            b'\\' if matches!(next, Some(b'{' | b'}')) => self.pos = i + 1,
            b'\\' => self.pos = after_escape(b, i),
            c if c == quote && (!long || is_triple(b, i)) => {
                self.pos = i + if long { 3 } else { 1 };
                self.frames.pop();
            }
            b'\n' | b'\r' if !long => return Err(self.string_refusal()),
            b'\n' | b'\r' => self.pos = i + line_end_len(b, i),
            b'{' if next == Some(b'{') => self.pos = i + 2,
            b'{' => {
                self.pos = i + 1;
                self.frames.push(Frame::Code { long, depth: 0 });
            }
            _ => self.pos = i + 1,
        }
        Ok(())
    }

    /// Reads the code of a hole. The hole ends at a `}` with no bracket open in it. A `:` with no
    /// bracket open starts the format.
    fn code_step(&mut self, long: bool, depth: usize) -> Result<(), Refusal> {
        let (i, b) = (self.pos, self.b);
        match b[i] {
            b'{' | b'(' | b'[' => {
                self.set_top(Frame::Code {
                    long,
                    depth: depth + 1,
                });
                self.pos = i + 1;
            }
            b')' | b']' => {
                self.set_top(Frame::Code {
                    long,
                    depth: depth.saturating_sub(1),
                });
                self.pos = i + 1;
            }
            b'}' if depth == 0 => {
                self.frames.pop();
                self.pos = i + 1;
            }
            b'}' => {
                self.set_top(Frame::Code {
                    long,
                    depth: depth - 1,
                });
                self.pos = i + 1;
            }
            b':' if depth == 0 => {
                self.set_top(Frame::Format { long });
                self.pos = i + 1;
            }
            b'#' => self.pos = self.line_end_from(i),
            b'"' | b'\'' => self.start_string(i)?,
            _ => self.pos = i + 1,
        }
        Ok(())
    }

    /// Reads the format of a hole. Each `{` starts a hole, also in `{{`. A short string cannot go on
    /// to the next line in its format.
    fn format_step(&mut self, long: bool) -> Result<(), Refusal> {
        let (i, b) = (self.pos, self.b);
        let next = b.get(i + 1).copied();
        match b[i] {
            b'\\' if matches!(next, Some(b'{' | b'}')) => self.pos = i + 1,
            b'\\' => self.pos = after_escape(b, i),
            b'}' => {
                self.frames.pop();
                self.pos = i + 1;
            }
            b'{' => {
                self.frames.push(Frame::Code { long, depth: 0 });
                self.pos = i + 1;
            }
            b'\n' | b'\r' if !long => return Err(self.string_refusal()),
            b'\n' | b'\r' => self.pos = i + line_end_len(b, i),
            _ => self.pos = i + 1,
        }
        Ok(())
    }

    /// Reads a string whose quote is at `at`. At the top of the file, the string is a token. A
    /// string with a prefix such as `f` opens a text frame. Any other string is read to its end
    /// here. A string that does not end is refused, with the line of the outer string.
    fn start_string(&mut self, at: usize) -> Result<(), Refusal> {
        let top = self.frames.is_empty();
        let (b, text) = (self.b, self.text);
        let quote = b[at];
        let long = is_triple(b, at);
        let body = at + if long { 3 } else { 1 };
        let prefix = &text[self.word_start(at)..at];
        if top {
            self.string_line = self.line_of(at);
        }
        if FORMAT_PREFIXES
            .iter()
            .any(|p| prefix.eq_ignore_ascii_case(p))
        {
            if top {
                self.push(Kind::Str(None), at);
            }
            self.frames.push(Frame::Text { quote, long });
            self.pos = body;
            return Ok(());
        }
        let Some(close) = self.plain_close(quote, long, body) else {
            return Err(self.string_refusal());
        };
        if top {
            let inner = &text[body..close];
            let tag_form = !long && prefix.is_empty() && !inner.contains('\\');
            self.push(Kind::Str(tag_form.then_some(inner)), at);
        }
        self.pos = close + if long { 3 } else { 1 };
        Ok(())
    }

    /// The place of the quote that closes a string without holes, whose text starts at `i`. A short
    /// string ends on its line. A long string can have line ends. It gives `None` when the string
    /// does not end.
    fn plain_close(&self, quote: u8, long: bool, mut i: usize) -> Option<usize> {
        let b = self.b;
        while i < b.len() {
            match b[i] {
                b'\\' => i = after_escape(b, i),
                c if c == quote && (!long || is_triple(b, i)) => return Some(i),
                b'\n' | b'\r' if !long => return None,
                _ => i += 1,
            }
        }
        None
    }
}
