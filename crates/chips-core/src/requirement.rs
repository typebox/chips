//! Reads the header of a requirement: its id and its title. The header is a small part of YAML, as
//! `DD-header-is-a-small-part-of-yaml` says, so chips reads each of its lines by hand.

use std::fmt::Display;

/// The largest requirement that chips reads, in bytes. A larger file is refused.
pub const MAX_LEN: usize = 1 << 20;

/// The id and the title of a requirement, as the bytes of the file.
#[derive(Debug, PartialEq, Eq)]
pub struct Requirement<'a> {
    /// The id, such as `RQ-one-door`.
    pub id: &'a [u8],
    /// The title, as it is written in the header.
    pub title: &'a [u8],
}

/// Why chips refuses a document. Nothing is printed for it on standard output.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A line is wrong. `line` is its number, and the first line has the number 1.
    Line {
        /// The number of the wrong line, from 1.
        line: usize,
        /// What is wrong with the line, in words.
        reason: &'static str,
    },
    /// Something is missing, or the document is not chips's kind of file. No line is to blame.
    Document(&'static str),
}

/// What a line of the header says.
#[derive(Debug, PartialEq, Eq)]
pub enum HeaderLine<'a> {
    /// The id, without `id: `.
    Id(&'a [u8]),
    /// The title, without `title: `.
    Title(&'a [u8]),
}

/// The first line of `text` without its line end, and the text after that line end.
///
/// A line ends with `\n` or with `\r\n`, and the last line can have no line end. A `\r` in another
/// place is a part of the line. It returns `None` only for an empty text.
pub fn next_line(text: &[u8]) -> Option<(&[u8], &[u8])> {
    if text.is_empty() {
        return None;
    }
    let mut i = 0;
    while i < text.len() {
        if text[i] == b'\n' {
            // A `\r` before the `\n` is a part of the line end, and not of the line.
            let end = if i > 0 && text[i - 1] == b'\r' {
                i - 1
            } else {
                i
            };
            return Some((&text[..end], &text[i + 1..]));
        }
        i += 1;
    }
    Some((text, &text[text.len()..]))
}

/// Reads one line of the header, without its line end. It returns `None` when the line is not
/// `id: ` with a good id, or `title: ` with a good title.
pub fn header_line(line: &[u8]) -> Option<HeaderLine<'_>> {
    if let Some(id) = after_prefix(line, b"id: ") {
        return is_id(id).then_some(HeaderLine::Id(id));
    }
    let title = after_prefix(line, b"title: ")?;
    is_title(title).then_some(HeaderLine::Title(title))
}

/// Reads the id and the title of the requirement in `text`, and nothing else of it.
///
/// The header is the first line `---`, then one line `id: ` and one line `title: ` in any order,
/// then a line `---`. The text after the header must hold a character that is not a space, a tab
/// or a line end. Only the first header counts.
///
/// # Errors
///
/// A [`Refusal`] with the number of the first wrong line, or with no line when something is
/// missing. A file that is larger than [`MAX_LEN`], or that is not UTF-8, has no line.
pub fn read_requirement(text: &[u8]) -> Result<Requirement<'_>, Refusal> {
    text_of(text)?;
    let Some((first, mut rest)) = next_line(text) else {
        return Err(line_refusal(1, "the first line is not ---"));
    };
    if first != b"---" {
        return Err(line_refusal(1, "the first line is not ---"));
    }
    let (mut id, mut title) = (None, None);
    let mut number = 1;
    loop {
        number += 1;
        let Some((line, next)) = next_line(rest) else {
            return Err(Refusal::Document("the header does not end with ---"));
        };
        rest = next;
        if line == b"---" {
            break;
        }
        match header_line(line) {
            Some(HeaderLine::Id(value)) if id.is_none() => id = Some(value),
            Some(HeaderLine::Title(value)) if title.is_none() => title = Some(value),
            Some(HeaderLine::Id(_)) => {
                return Err(line_refusal(number, "the header has a second id"));
            }
            Some(HeaderLine::Title(_)) => {
                return Err(line_refusal(number, "the header has a second title"));
            }
            None => {
                return Err(line_refusal(
                    number,
                    "the line is not an id or a title of the header",
                ));
            }
        }
    }
    let Some(id) = id else {
        return Err(Refusal::Document("the header has no id"));
    };
    let Some(title) = title else {
        return Err(Refusal::Document("the header has no title"));
    };
    if !rest
        .iter()
        .any(|b| !matches!(b, b' ' | b'\t' | b'\n' | b'\r'))
    {
        return Err(Refusal::Document("the text after the header is empty"));
    }
    Ok(Requirement { id, title })
}

/// The text of a document with these bytes. It must be at most [`MAX_LEN`] bytes, and UTF-8.
///
/// # Errors
///
/// A [`Refusal`] without a line, for a file that is larger or not UTF-8.
pub fn text_of(bytes: &[u8]) -> Result<&str, Refusal> {
    if bytes.len() > MAX_LEN {
        return Err(Refusal::Document("the file is larger than 1 MiB"));
    }
    std::str::from_utf8(bytes).map_err(|_| Refusal::Document("the file is not UTF-8"))
}

fn line_refusal(line: usize, reason: &'static str) -> Refusal {
    Refusal::Line { line, reason }
}

/// The message on standard error for a document at `path` that chips refuses: `<path>:<line>:
/// <reason>` when a line is to blame, and `<path>: <reason>` when none is.
pub fn refusal_message(path: impl Display, refusal: &Refusal) -> String {
    match refusal {
        Refusal::Line { line, reason } => format!("{path}:{line}: {reason}"),
        Refusal::Document(reason) => format!("{path}: {reason}"),
    }
}

/// The bytes of `line` after `prefix`, when `line` starts with `prefix`.
fn after_prefix<'a>(line: &'a [u8], prefix: &[u8]) -> Option<&'a [u8]> {
    let mut i = 0;
    while i < prefix.len() {
        if i >= line.len() || line[i] != prefix[i] {
            return None;
        }
        i += 1;
    }
    Some(&line[prefix.len()..])
}

/// Whether `id` is `RQ-` and one or more words, with one `-` between the words. A word has only
/// the bytes `a` to `z` and `0` to `9`.
pub fn is_id(id: &[u8]) -> bool {
    if id.len() < 4 || id[0] != b'R' || id[1] != b'Q' || id[2] != b'-' {
        return false;
    }
    // True when the next byte must start a word.
    let mut need_word = true;
    let mut i = 3;
    while i < id.len() {
        match id[i] {
            b'-' if !need_word => need_word = true,
            b'a'..=b'z' | b'0'..=b'9' => need_word = false,
            _ => return false,
        }
        i += 1;
    }
    !need_word
}

/// Whether `title` is not empty, and YAML reads it as the same text. It refuses the forms that
/// `RQ-yaml-reads-the-same-header` lists.
pub(crate) fn is_title(title: &[u8]) -> bool {
    if title.is_empty() {
        return false;
    }
    let first = title[0];
    let last = title[title.len() - 1];
    if matches!(
        first,
        b' ' | b'-'
            | b'?'
            | b':'
            | b','
            | b'['
            | b']'
            | b'{'
            | b'}'
            | b'#'
            | b'&'
            | b'*'
            | b'!'
            | b'|'
            | b'>'
            | b'\''
            | b'"'
            | b'%'
            | b'@'
            | b'`'
    ) {
        return false;
    }
    if last == b' ' || last == b':' {
        return false;
    }
    let mut i = 0;
    while i < title.len() {
        if title[i] == b':' && i + 1 < title.len() && title[i + 1] == b' ' {
            return false;
        }
        if title[i] == b'#' && i > 0 && title[i - 1] == b' ' {
            return false;
        }
        if is_forbidden_at(title, i) {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether the byte at `i` starts a control character, or a character that a title cannot hold.
/// A character of two or three bytes is seen at its first byte, with the bytes after it.
fn is_forbidden_at(s: &[u8], i: usize) -> bool {
    let b = s[i];
    let next = if i + 1 < s.len() { s[i + 1] } else { 0 };
    let after = if i + 2 < s.len() { s[i + 2] } else { 0 };
    b < 0x20
        || b == 0x7F
        // U+0080 to U+009F, the C1 controls
        || (b == 0xC2 && matches!(next, 0x80..=0x9F))
        // U+2028 and U+2029
        || (b == 0xE2 && next == 0x80 && (after == 0xA8 || after == 0xA9))
        // U+FEFF
        || (b == 0xEF && next == 0xBB && after == 0xBF)
        // U+FFFE and U+FFFF
        || (b == 0xEF && next == 0xBF && (after == 0xBE || after == 0xBF))
}
