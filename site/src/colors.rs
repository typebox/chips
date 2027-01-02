//! The colors of the Rust code in the kitchen. This finds the words of Rust and nothing more, so the
//! site needs no library and no script for it. The letters of the code never change.

/// The words that Rust keeps for itself.
const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "static", "struct", "super", "trait", "true", "type", "union",
    "unsafe", "use", "where", "while",
];

/// The types with a small first letter.
const TYPES: &[&str] = &[
    "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "str", "u8", "u16",
    "u32", "u64", "u128", "usize",
];

/// The kind of each byte of `code`: a class of `style.css`, or nothing. Give the whole file, because a
/// line in the middle can be inside a comment or a string.
pub fn kinds(code: &str) -> Vec<&'static str> {
    let b = code.as_bytes();
    let at = |i: usize| b.get(i).copied().unwrap_or(0);
    let mut out = vec![""; b.len()];
    let mut i = 0;
    while i < b.len() {
        let start = i;
        let kind = match b[i] {
            b'/' if at(i + 1) == b'/' => {
                i = code[i..].find('\n').map_or(b.len(), |n| i + n);
                "c"
            }
            b'/' if at(i + 1) == b'*' => {
                i = comment_end(b, i);
                "c"
            }
            b'"' => {
                i = quote_end(b, i);
                "s"
            }
            b'\'' => {
                // `'a'` is a character, and `'a` is the name of a lifetime.
                let wide = code[i + 1..].chars().next().map_or(0, char::len_utf8);
                if at(i + 1) == b'\\' || at(i + 1 + wide) == b'\'' {
                    i = quote_end(b, i);
                    "s"
                } else {
                    i = word_end(b, i + 1);
                    "t"
                }
            }
            c if c.is_ascii_digit() => {
                i = word_end(b, i);
                if at(i) == b'.' && at(i + 1).is_ascii_digit() {
                    i = word_end(b, i + 1);
                }
                "n"
            }
            c if is_word(c) => {
                i = word_end(b, i);
                let word = &code[start..i];
                let signs = b[i..].iter().take_while(|c| **c == b'#').count();
                if matches!(word, "r" | "br" | "cr") && at(i + signs) == b'"' {
                    // In a raw string, only a quote with the same number of `#` is the end.
                    let end = format!("\"{}", "#".repeat(signs));
                    let inside = i + signs + 1;
                    i = code[inside..]
                        .find(&end)
                        .map_or(b.len(), |n| inside + n + end.len());
                    "s"
                } else if matches!(word, "b" | "c") && at(i) == b'"'
                    || word == "b" && at(i) == b'\''
                {
                    i = quote_end(b, i);
                    "s"
                } else if KEYWORDS.contains(&word) {
                    "k"
                } else if TYPES.contains(&word) || c.is_ascii_uppercase() {
                    "t"
                } else if at(i) == b'(' || at(i) == b'!' && at(i + 1) != b'=' {
                    "f"
                } else {
                    ""
                }
            }
            _ => {
                i += 1;
                ""
            }
        };
        out[start..i].fill(kind);
    }
    out
}

/// True for a byte of a name or a number. A letter that is not ASCII has only such bytes.
fn is_word(c: u8) -> bool {
    c == b'_' || c.is_ascii_alphanumeric() || !c.is_ascii()
}

fn word_end(b: &[u8], from: usize) -> usize {
    b[from..]
        .iter()
        .position(|c| !is_word(*c))
        .map_or(b.len(), |n| from + n)
}

/// The place after the quote that ends what starts at `from`. A `\` takes the next byte with it.
fn quote_end(b: &[u8], from: usize) -> usize {
    let mut i = from + 1;
    while i < b.len() && b[i] != b[from] {
        i += if b[i] == b'\\' { 2 } else { 1 };
    }
    (i + 1).min(b.len())
}

/// The place after a `/* */` comment, which can have others inside it.
fn comment_end(b: &[u8], from: usize) -> usize {
    let (mut i, mut depth) = (from, 0);
    while i < b.len() {
        match b.get(i..i + 2) {
            Some(b"/*") => depth += 1,
            Some(b"*/") => depth -= 1,
            _ => {
                i += 1;
                continue;
            }
        }
        i += 2;
        if depth == 0 {
            return i;
        }
    }
    b.len()
}

#[cfg(test)]
mod tests {
    use super::kinds;

    /// The parts of `code` that have a color, each with its class in front.
    fn parts(code: &str) -> Vec<String> {
        let all = kinds(code);
        let mut out: Vec<String> = Vec::new();
        for (i, c) in code.char_indices() {
            if all[i].is_empty() {
                continue;
            }
            if i == 0 || all[i - 1] != all[i] {
                out.push(format!("{}:", all[i]));
            }
            out.last_mut().unwrap().push(c);
        }
        out
    }

    #[test]
    fn a_word_has_its_kind() {
        assert_eq!(
            parts("let x: Vec<u8> = go(1.5, 0..2)?; x != 3; say!()"),
            [
                "k:let", "t:Vec", "t:u8", "f:go", "n:1.5", "n:0", "n:2", "n:3", "f:say"
            ]
        );
    }

    #[test]
    fn a_quote_is_a_string_a_character_or_a_lifetime() {
        assert_eq!(
            parts(r##"&'a str '\'' 'é' b'"' "a\"b" r#"c"d"# b"e" r"\" fin"##),
            [
                "t:'a",
                "t:str",
                r"s:'\''",
                "s:'é'",
                "s:b'\"'",
                r#"s:"a\"b""#,
                r##"s:r#"c"d"#"##,
                "s:b\"e\"",
                r#"s:r"\""#
            ]
        );
    }

    #[test]
    fn a_comment_hides_what_is_in_it() {
        assert_eq!(
            parts("// let \"\nfn /* a /* b */ \" */ if"),
            ["c:// let \"", "k:fn", "c:/* a /* b */ \" */", "k:if"]
        );
        for open in ["\"a", "'\\", "/* a", "r#\"a\"", "b'", "'"] {
            assert_eq!(kinds(open).len(), open.len());
        }
    }
}
