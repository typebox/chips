//! Reads a file of Rust as far as chips needs it: the line of each test, and the ids of the
//! requirements that its tags name. chips reads what Rust reads as code, and nothing in a comment,
//! a string or a character. The file is read in two steps: first the parts of code, then the
//! attributes and the functions. Each step goes once through the file, so the time grows with its
//! size. Where a line is not clear, chips refuses the file and names the first wrong line.

use chips_core::Refusal;
use chips_tests::Scenarios;
use std::collections::{BTreeSet, HashSet};

/// A line that chips refuses: its number, and the reason in words.
type Fault = (usize, &'static str);

const COMMENT: &str = "a comment does not end";
const STRING: &str = "a string does not end";
const CHARACTER: &str = "a character does not end";
const RAW_STRING: &str = "a raw string does not end";
const ATTRIBUTE: &str = "an attribute does not end";
const TAG_FORM: &str = "a tag has another form";
const NOT_AN_ID: &str = "a tag names no requirement of the list";
const NO_TEST: &str = "a tag has no test after it";
const INNER_TAG: &str = "a tag is not for an inner attribute with !";

/// The index of a `[` that has no `]`.
const NO_CLOSE: usize = usize::MAX;

/// One part of a file, as chips reads it. Each token has the line where it starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tok<'a> {
    /// A word: a name, a keyword, or a raw identifier such as `r#fn`.
    Word(&'a str),
    /// A string, with its text between the quotes. `plain` is false for a raw string.
    Str { text: &'a str, plain: bool },
    /// `#`
    Hash,
    /// `!`
    Bang,
    /// `[`
    Open,
    /// `]`
    Close,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `::`
    Colons,
    /// Any other mark, a lifetime or a character. None of them is a word.
    Other,
}

/// A token and the line where it starts.
type Token<'a> = (Tok<'a>, usize);

/// Reads the tests of a file of Rust: the line of each function that is a test, with each id that
/// its tags name. `text` is the file and `ids` are the ids of the requirements of the list.
///
/// # Errors
///
/// The first wrong line of the file, when chips refuses it. A comment, a string or a character
/// that does not end is the wrong line, also when another line before it is wrong.
pub fn scenarios(text: &str, ids: &HashSet<&str>) -> Result<Scenarios, Refusal> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let tokens = lex(text).map_err(refusal)?;
    check(&tokens, ids).map_err(refusal)
}

fn refusal((line, reason): Fault) -> Refusal {
    Refusal::Line { line, reason }
}

/// Whether a character is whitespace in the rules of chips: the characters of Rust that are
/// Pattern_White_Space.
fn is_space(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t'
            | '\n'
            | '\r'
            | '\u{0B}'
            | '\u{0C}'
            | '\u{85}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

/// Whether a character is part of a word: a letter, a digit, `_`, or a character from U+0080 on
/// that is not whitespace.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || (!c.is_ascii() && !is_space(c))
}

/// The number of bytes at the start of `s` that are word characters.
fn word_len(s: &str) -> usize {
    s.char_indices()
        .find(|&(_, c)| !is_word(c))
        .map_or(s.len(), |(i, _)| i)
}

/// The tokens of the code of a file. The parts that are not code, such as a comment, a string or a
/// character, give no token. An error is the line of a part that does not end.
fn lex(src: &str) -> Result<Vec<Token<'_>>, Fault> {
    let mut lx = Lexer {
        src,
        pos: 0,
        line: 1,
        out: Vec::new(),
    };
    while let Some(c) = lx.rest().chars().next() {
        let line = lx.line;
        let rest = lx.rest();
        let next = rest[c.len_utf8()..].chars().next();
        if is_space(c) {
            lx.go(lx.pos + c.len_utf8());
        } else if c == '/' && next == Some('/') {
            let end = rest.find('\n').unwrap_or(rest.len());
            lx.go(lx.pos + end);
        } else if c == '/' && next == Some('*') {
            let end = block_end(rest).ok_or((line, COMMENT))?;
            lx.go(lx.pos + end);
        } else if c == '"' {
            let end = string_end(rest, 1).ok_or((line, STRING))?;
            lx.emit(Tok::Str {
                text: &rest[1..end],
                plain: true,
            });
            lx.go(lx.pos + end + 1);
        } else if c == '\'' {
            char_or_lifetime(&mut lx, line)?;
        } else if c == ':' && next == Some(':') {
            lx.emit(Tok::Colons);
            lx.go(lx.pos + 2);
        } else if is_word(c) {
            word(&mut lx, line)?;
        } else {
            let tok = match c {
                '#' => Tok::Hash,
                '!' => Tok::Bang,
                '[' => Tok::Open,
                ']' => Tok::Close,
                '(' => Tok::LParen,
                ')' => Tok::RParen,
                _ => Tok::Other,
            };
            lx.emit(tok);
            lx.go(lx.pos + c.len_utf8());
        }
    }
    Ok(lx.out)
}

/// The state of the lexer: the text, where it is, the line there, and the tokens so far.
struct Lexer<'a> {
    src: &'a str,
    /// The byte where the next part starts. It is always a character boundary.
    pos: usize,
    /// The line of `pos`, from 1.
    line: usize,
    out: Vec<Token<'a>>,
}

impl<'a> Lexer<'a> {
    /// The text from `pos` to the end.
    fn rest(&self) -> &'a str {
        let src = self.src;
        &src[self.pos..]
    }

    /// Moves `pos` to the byte `to`, and counts the line ends that it passes.
    fn go(&mut self, to: usize) {
        self.line += self.src[self.pos..to]
            .bytes()
            .filter(|&b| b == b'\n')
            .count();
        self.pos = to;
    }

    /// Adds a token that starts on the current line.
    fn emit(&mut self, tok: Tok<'a>) {
        self.out.push((tok, self.line));
    }
}

/// A character `'`: a character such as `'x'` or `'\''`, or else a lifetime or a label. The name
/// of a lifetime is not a word, so `'fn` is not `fn`.
fn char_or_lifetime(lx: &mut Lexer<'_>, line: usize) -> Result<(), Fault> {
    let rest = lx.rest();
    let mut after = rest[1..].chars();
    match after.next() {
        Some('\\') => {
            // `'\`, one character, and all up to the next `'`. The text can have line ends.
            let escaped = after.next().ok_or((line, CHARACTER))?;
            let from = 2 + escaped.len_utf8();
            let close = rest[from..].find('\'').ok_or((line, CHARACTER))?;
            lx.emit(Tok::Other);
            lx.go(lx.pos + from + close + 1);
        }
        Some(c) if rest[1 + c.len_utf8()..].starts_with('\'') => {
            lx.emit(Tok::Other);
            lx.go(lx.pos + 1 + c.len_utf8() + 1);
        }
        _ => {
            lx.emit(Tok::Other);
            lx.go(lx.pos + 1);
            let name = word_len(lx.rest());
            lx.go(lx.pos + name);
        }
    }
    Ok(())
}

/// A word. The raw strings `r"..."`, `br"..."` and `cr"..."` start with a word, and so do the raw
/// identifiers `r#fn`. Each of them is one token.
fn word<'a>(lx: &mut Lexer<'a>, line: usize) -> Result<(), Fault> {
    let rest = lx.rest();
    let len = word_len(rest);
    let word = &rest[..len];
    if matches!(word, "r" | "br" | "cr") {
        let hashes = rest[len..].bytes().take_while(|&b| b == b'#').count();
        let after = len + hashes;
        if rest[after..].starts_with('"') {
            let close = raw_end(rest, after + 1, hashes).ok_or((line, RAW_STRING))?;
            let text = &rest[after + 1..close];
            lx.emit(Tok::Str { text, plain: false });
            lx.go(lx.pos + close + 1 + hashes);
            return Ok(());
        }
        if word == "r" && hashes == 1 && rest[after..].chars().next().is_some_and(is_word) {
            let end = after + word_len(&rest[after..]);
            lx.emit(Tok::Word(&rest[..end]));
            lx.go(lx.pos + end);
            return Ok(());
        }
    }
    lx.emit(Tok::Word(word));
    lx.go(lx.pos + len);
    Ok(())
}

/// The index in `rest` of the `*/` that closes the comment at the start of `rest`. Comments in a
/// comment nest, so each `*/` closes the last `/*` that is still open.
fn block_end(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    let mut depth = 0usize;
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'/' && bytes[i + 1] == b'*' {
            depth += 1;
            i += 2;
        } else if bytes[i] == b'*' && bytes[i + 1] == b'/' {
            depth -= 1;
            i += 2;
            if depth == 0 {
                return Some(i);
            }
        } else {
            i += 1;
        }
    }
    None
}

/// The index in `rest` of the `"` that ends a string, when the search starts at `from`. A `\` and
/// the byte after it are a pair, so `\"` does not end the string.
fn string_end(rest: &str, from: usize) -> Option<usize> {
    let bytes = rest.as_bytes();
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return Some(i),
            _ => i += 1,
        }
    }
    None
}

/// The index in `rest` of the `"` that ends a raw string, when the search starts at `from`. That
/// `"` has `hashes` `#` after it.
fn raw_end(rest: &str, from: usize, hashes: usize) -> Option<usize> {
    let bytes = rest.as_bytes();
    (from..bytes.len()).find(|&i| {
        bytes[i] == b'"'
            && bytes
                .get(i + 1..i + 1 + hashes)
                .is_some_and(|marks| marks.iter().all(|&b| b == b'#'))
    })
}

/// The closed brackets of the tokens: for each `[`, the index of the `]` that belongs to it, or
/// [`NO_CLOSE`]. Only the marks in code count, so a bracket in a string does not.
fn closes(tokens: &[Token<'_>]) -> Vec<usize> {
    let mut close = vec![NO_CLOSE; tokens.len()];
    let mut open = Vec::new();
    for (i, (tok, _)) in tokens.iter().enumerate() {
        match tok {
            Tok::Open => open.push(i),
            Tok::Close => {
                if let Some(o) = open.pop() {
                    close[o] = i;
                }
            }
            _ => {}
        }
    }
    close
}

/// The name of an attribute: the last word of its name, and the index after the name. A name is
/// one or more words with `::` between them, and perhaps a `::` before the first one.
fn name<'a>(body: &[Token<'a>]) -> (Option<&'a str>, usize) {
    let mut k = usize::from(matches!(body.first(), Some((Tok::Colons, _))));
    let mut last = None;
    while let Some(&(Tok::Word(word), _)) = body.get(k) {
        last = Some(word);
        k += 1;
        if matches!(body.get(k), Some((Tok::Colons, _)))
            && matches!(body.get(k + 1), Some((Tok::Word(_), _)))
        {
            k += 1;
        } else {
            break;
        }
    }
    (last, k)
}

/// The state of the check of one file.
struct Checker<'i> {
    /// The ids of the requirements of the list.
    ids: &'i HashSet<&'i str>,
    /// The ids of the tags that wait for their function, in the order of the file.
    group: Vec<String>,
    /// The line of the first tag of the group, when there is a tag.
    group_first: Option<usize>,
    /// Whether the group has an attribute that makes its function a test.
    has_test: bool,
    /// The line of each function that is a test, with each id that a tag on it names.
    found: BTreeSet<(usize, String)>,
    /// The wrong line with the lowest number, and its reason.
    wrong: Option<Fault>,
}

/// Checks the tokens of a file: the tags, the tests and the functions. It gives the tests with
/// their ids, or the first wrong line.
///
/// A group is what comes between the tags and their function: attributes, and the words before
/// `fn`. Anything else ends the group. A tag in a group that ends without a test is wrong.
fn check(tokens: &[Token<'_>], ids: &HashSet<&str>) -> Result<Scenarios, Fault> {
    let close = closes(tokens);
    let mut c = Checker {
        ids,
        group: Vec::new(),
        group_first: None,
        has_test: false,
        found: BTreeSet::new(),
        wrong: None,
    };
    let mut i = 0;
    while let Some(&(tok, line)) = tokens.get(i) {
        let next = match tok {
            Tok::Hash => c.hash(tokens, &close, i),
            Tok::Word(word) => Some(c.word(tokens, i, word, line)),
            _ => {
                c.break_group();
                Some(i + 1)
            }
        };
        match next {
            Some(n) => i = n,
            // An attribute with no end: the rest of the file is part of it, so chips stops here.
            None => break,
        }
    }
    c.break_group();
    match c.wrong {
        Some(fault) => Err(fault),
        None => Ok(c.found),
    }
}

impl Checker<'_> {
    /// Records a wrong line, when it has a lower number than the one kept.
    fn fault(&mut self, line: usize, reason: &'static str) {
        if self.wrong.is_none_or(|(kept, _)| line < kept) {
            self.wrong = Some((line, reason));
        }
    }

    /// Ends the group. Its tags had no function, so the first of them is wrong.
    fn break_group(&mut self) {
        if let Some(first) = self.group_first.take() {
            self.fault(first, NO_TEST);
        }
        self.group.clear();
        self.has_test = false;
    }

    /// Reads a `#` at index `i`: an attribute, or an inner attribute with `!`. It gives the index
    /// after the attribute, or `None` when the attribute does not end.
    fn hash(&mut self, tokens: &[Token<'_>], close: &[usize], i: usize) -> Option<usize> {
        let line = tokens[i].1;
        let (open, inner) = match tokens.get(i + 1) {
            Some(&(Tok::Open, _)) => (i + 1, false),
            Some(&(Tok::Bang, _)) if matches!(tokens.get(i + 2), Some(&(Tok::Open, _))) => {
                (i + 2, true)
            }
            _ => {
                self.break_group();
                return Some(i + 1);
            }
        };
        let end = close[open];
        if end == NO_CLOSE {
            self.break_group();
            self.fault(line, ATTRIBUTE);
            return None;
        }
        let body = &tokens[open + 1..end];
        if inner {
            // An inner attribute is for the thing around it, so it cannot be between a tag and its test.
            if name(body).0 == Some("requirement") {
                self.fault(line, INNER_TAG);
            }
            self.break_group();
        } else {
            self.attribute(body, line);
        }
        Some(end + 1)
    }

    /// Reads the body of an outer attribute that starts with `#` on `line`. A tag joins the group,
    /// and an attribute with `test` at the end of its name makes the group a test.
    fn attribute(&mut self, body: &[Token<'_>], line: usize) {
        let (last, end) = name(body);
        let Some(last) = last else {
            return;
        };
        if last == "requirement" {
            match &body[end..] {
                [
                    (Tok::LParen, _),
                    (Tok::Str { text, plain: true }, _),
                    (Tok::RParen, _),
                ] if !text.contains('\\') => {
                    if self.ids.contains(text) {
                        self.group.push(text.to_string());
                        if self.group_first.is_none() {
                            self.group_first = Some(line);
                        }
                    } else {
                        self.fault(line, NOT_AN_ID);
                    }
                }
                _ => self.fault(line, TAG_FORM),
            }
        }
        if last.ends_with("test") {
            self.has_test = true;
        }
    }

    /// Reads a word at index `i`. It gives the index after the words that the group allows, and
    /// `fn` ends the group with its function on `line`.
    fn word(&mut self, tokens: &[Token<'_>], i: usize, word: &str, line: usize) -> usize {
        match word {
            "pub" => {
                if let Some(&(Tok::LParen, _)) = tokens.get(i + 1) {
                    let mut j = i + 2;
                    while let Some(&(Tok::Word(_) | Tok::Colons, _)) = tokens.get(j) {
                        j += 1;
                    }
                    if let Some(&(Tok::RParen, _)) = tokens.get(j) {
                        return j + 1;
                    }
                    self.break_group();
                }
                i + 1
            }
            "extern" => match tokens.get(i + 1) {
                Some(&(Tok::Str { .. }, _)) => i + 2,
                _ => i + 1,
            },
            "async" | "const" | "safe" | "unsafe" => i + 1,
            "fn" => {
                self.function(line);
                i + 1
            }
            _ => {
                self.break_group();
                i + 1
            }
        }
    }

    /// A function on `line` ends the group. Its tags are kept when it is a test, and each one is
    /// wrong otherwise.
    fn function(&mut self, line: usize) {
        if self.has_test {
            for id in std::mem::take(&mut self.group) {
                self.found.insert((line, id));
            }
            self.group_first = None;
        }
        self.break_group();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: &str = "RQ-one-door";

    /// The tests of a file, as the reader gives them: the line of each function, with each id.
    fn read(text: &str) -> Result<Vec<(usize, String)>, Fault> {
        let ids: HashSet<&str> = [ONE, "RQ-back-door"].into_iter().collect();
        match scenarios(text, &ids) {
            Ok(found) => Ok(found.into_iter().collect()),
            Err(Refusal::Line { line, reason }) => Err((line, reason)),
            Err(Refusal::Document(reason)) => panic!("no line for: {reason}"),
        }
    }

    #[test]
    fn a_tag_on_a_test_names_the_line_of_fn() {
        let text = "#[test]\n#[requirement(\"RQ-one-door\")]\nfn opens() {}\n";
        assert_eq!(read(text), Ok(vec![(3, ONE.to_string())]));
    }

    #[test]
    fn a_tag_in_a_comment_is_no_tag_and_the_quote_is_a_character() {
        let text = "/* Not today:\n#[test]\n#[requirement(\"RQ-back-door\")]\nfn back() {} */\nconst QUOTE: char = '\"';\n";
        assert_eq!(read(text), Ok(vec![]));
    }

    #[test]
    fn a_tag_in_a_string_is_no_tag() {
        let text =
            "const S: &str = \"\n#[test]\n#[requirement(\\\"RQ-one-door\\\")]\nfn a() {}\";\n";
        assert_eq!(read(text), Ok(vec![]));
    }

    #[test]
    fn a_quote_in_a_character_starts_no_string() {
        let text = "const Q: char = '\"';\n#[test]\n#[requirement(\"RQ-one-door\")]\nfn a() {}\n";
        assert_eq!(read(text), Ok(vec![(4, ONE.to_string())]));
    }

    #[test]
    fn an_escaped_quote_character_ends_at_its_second_quote() {
        let text = "const Q: char = '\\'';\n#[test]\n#[requirement(\"RQ-one-door\")]\nfn a() {}\n";
        assert_eq!(read(text), Ok(vec![(4, ONE.to_string())]));
    }

    #[test]
    fn a_lifetime_named_fn_is_no_function() {
        let text = "#[test]\n#[requirement(\"RQ-one-door\")]\n'fn a() {}\n";
        assert_eq!(read(text), Err((2, NO_TEST)));
    }

    #[test]
    fn an_unclosed_comment_names_its_first_line() {
        let text = "#[requirement(\"RQ-one-door\")]\n/* x\n/* y */\n";
        assert_eq!(read(text), Err((2, COMMENT)));
    }

    #[test]
    fn an_unclosed_string_wins_over_an_earlier_wrong_tag() {
        let text = "#[requirement]\nfn a() {}\n\"open\n";
        assert_eq!(read(text), Err((3, STRING)));
    }

    #[test]
    fn the_first_wrong_line_is_the_lowest() {
        let text = "#[requirement(\"RQ-no-door\")]\n#[test]\n#[requirement(r\"RQ-one-door\")]\nfn a() {}\n";
        assert_eq!(read(text), Err((1, NOT_AN_ID)));
    }

    #[test]
    fn a_raw_string_or_a_backslash_in_a_tag_is_another_form() {
        let raw = "#[test]\n#[requirement(r\"RQ-one-door\")]\nfn a() {}\n";
        assert_eq!(read(raw), Err((2, TAG_FORM)));
        let slash = "#[test]\n#[requirement(\"RQ-one-\\door\")]\nfn a() {}\n";
        assert_eq!(read(slash), Err((2, TAG_FORM)));
    }

    #[test]
    fn a_tag_with_no_test_names_its_line() {
        let text = "fn b() {}\n#[requirement(\"RQ-one-door\")]\nfn a() {}\n";
        assert_eq!(read(text), Err((2, NO_TEST)));
    }

    #[test]
    fn an_inner_tag_is_refused_on_its_line() {
        let text = "\n#![requirement(\"RQ-one-door\")]\n#[test]\nfn a() {}\n";
        assert_eq!(read(text), Err((2, INNER_TAG)));
    }

    #[test]
    fn an_attribute_that_does_not_end_is_named_on_its_hash() {
        let text = "#[test]\n#[requirement(\"RQ-one-door\")]\nfn a() {}\n#[a(\n";
        assert_eq!(read(text), Err((4, ATTRIBUTE)));
    }

    #[test]
    fn a_raw_name_is_not_a_tag() {
        let text = "#[r#requirement(\"RQ-one-door\")]\n#[test]\nfn a() {}\n";
        assert_eq!(read(text), Ok(vec![]));
    }

    #[test]
    fn a_raw_string_closes_on_the_same_number_of_hashes() {
        let text =
            "const S: &str = r#\"a \" b\"#;\n#[test]\n#[requirement(\"RQ-one-door\")]\nfn a() {}\n";
        assert_eq!(read(text), Ok(vec![(4, ONE.to_string())]));
    }

    #[test]
    fn characters_of_many_bytes_do_not_panic() {
        let text = "const C: char = 'é';\n#[test]\n#[requirement(\"RQ-one-door\")]\nfn é() {}\n";
        assert_eq!(read(text), Ok(vec![(4, ONE.to_string())]));
        assert_eq!(read("const C: char = '\\é';\n"), Ok(vec![]));
        assert_eq!(read("let s = \"ü"), Err((1, STRING)));
        let raw = "r#é\n#[test]\n#[requirement(\"RQ-one-door\")]\nfn a() {}\n";
        assert_eq!(read(raw), Ok(vec![(4, ONE.to_string())]));
    }

    #[test]
    fn long_texts_of_one_mark_are_read_in_one_pass() {
        assert_eq!(read(&"#[".repeat(300_000)), Err((1, ATTRIBUTE)));
        assert_eq!(read(&"/*".repeat(300_000)), Err((1, COMMENT)));
        assert!(read(&"'".repeat(300_000)).is_ok());
        let many =
            "#[a]\n".repeat(50_000) + "#[test]\n#[requirement(\"RQ-one-door\")]\nfn a() {}\n";
        assert_eq!(read(&many), Ok(vec![(50_003, ONE.to_string())]));
    }

    #[test]
    fn random_mixes_of_the_tricky_parts_never_panic() {
        const PARTS: &[&str] = &[
            "#",
            "!",
            "[",
            "]",
            "(",
            ")",
            "::",
            "\"",
            "'",
            "\\",
            "/*",
            "*/",
            "//",
            "\n",
            "r#",
            "r\"",
            "br\"",
            "é",
            "fn",
            "pub",
            "test",
            "requirement",
            "\"RQ-one-door\"",
            " ",
            "'x'",
            "'a",
            "extern",
            "#[test]",
            "#[requirement(\"RQ-one-door\")]",
            "r##\"",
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
