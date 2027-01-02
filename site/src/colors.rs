//! The colors of the code on the site. This finds the words of each language that the pages use and
//! nothing more, so the site needs no library and no script for it. The letters of the code never
//! change. A class of `style.css` gives each kind its color: `c` is a comment, `s` a string, `k` a
//! keyword, `t` a type or a name that gets a value, `n` a number, and `f` a function or a command.

/// The kind of each byte of `code`: a class, or nothing. `None` is a language with no colors, such as
/// plain text. The code must be whole from its start, because a line in the middle can be inside a
/// comment or a string.
pub fn kinds(language: &str, code: &str) -> Option<Vec<&'static str>> {
    Some(match language {
        "rust" => rust(code),
        "csharp" => program(code, CSHARP, "$@"),
        "python" => program(code, PYTHON, "fFrRbBuU"),
        "sh" => shell(code, false),
        "powershell" => shell(code, true),
        "json" | "toml" => data(code, language == "toml"),
        "gherkin" => gherkin(code),
        "diff" => diff(code),
        _ => return None,
    })
}

/// The words that C# keeps for itself. The names of its types are here too, as far as the pages need.
const CSHARP: &[&str] = &[
    "abstract",
    "async",
    "await",
    "base",
    "bool",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "false",
    "finally",
    "for",
    "foreach",
    "get",
    "if",
    "in",
    "int",
    "interface",
    "internal",
    "is",
    "long",
    "namespace",
    "new",
    "null",
    "object",
    "out",
    "override",
    "params",
    "private",
    "protected",
    "public",
    "readonly",
    "record",
    "ref",
    "return",
    "sealed",
    "set",
    "static",
    "string",
    "struct",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "using",
    "var",
    "virtual",
    "void",
    "while",
];

/// The words that Python keeps for itself, and `self`.
const PYTHON: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "self", "try",
    "while", "with", "yield",
];

/// The words of a shell that stand where a command can stand.
const SHELL: &[&str] = &[
    "do", "done", "elif", "else", "export", "fi", "for", "foreach", "if", "then", "until", "while",
];

/// The words at the start of a line of Gherkin.
const GHERKIN: &[&str] = &[
    "Feature:",
    "Rule:",
    "Background:",
    "Scenario:",
    "Scenario Outline:",
    "Example:",
    "Examples:",
    "Given ",
    "When ",
    "Then ",
    "And ",
    "But ",
    "* ",
];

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

fn rust(code: &str) -> Vec<&'static str> {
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

/// C# and Python. `before` has the letters that can stand in front of a string.
fn program(code: &str, keywords: &[&str], before: &str) -> Vec<&'static str> {
    let b = code.as_bytes();
    let python = keywords == PYTHON;
    let mut out = vec![""; b.len()];
    let mut i = 0;
    while i < b.len() {
        let start = i;
        let line_start = code[..i]
            .rsplit('\n')
            .next()
            .unwrap_or("")
            .trim()
            .is_empty();
        // The letters in front of a string, if one starts here.
        let sign = b[i..]
            .iter()
            .take_while(|c| before.as_bytes().contains(c))
            .count();
        let kind = if matches!(b.get(i + sign), Some(b'"' | b'\'')) {
            i = string_end(b, i + sign, &code[i..i + sign]);
            "s"
        } else if python && b[i] == b'#'
            || !python && (b[i..].starts_with(b"//") || b[i] == b'#' && line_start)
        {
            // In C#, a line such as `#region` is for the compiler, and a quote in it opens no string.
            i = line_end(b, i);
            "c"
        } else if !python && b[i..].starts_with(b"/*") {
            i = code[i + 2..]
                .find("*/")
                .map_or(b.len(), |n| start + 2 + n + 2);
            "c"
        } else if b[i].is_ascii_digit() {
            i = word_end(b, i);
            "n"
        } else if is_word(b[i]) {
            i = word_end(b, i);
            let word = &code[start..i];
            if keywords.contains(&word) {
                "k"
            } else if b.get(i) == Some(&b'(') && !code[..start].ends_with("class ") {
                "f"
            } else if b[start].is_ascii_uppercase() {
                "t"
            } else {
                ""
            }
        } else {
            i += 1;
            ""
        };
        out[start..i].fill(kind);
    }
    out
}

/// The place after a string of C# or Python. `from` is its first quote, and `sign` is what stands in
/// front of it. With `$` or `f`, a string has holes with code in them, and that code can have strings
/// too. The string with its holes is one thing here.
fn string_end(b: &[u8], from: usize, sign: &str) -> usize {
    let quote = b[from];
    let size = if b[from..].starts_with(&[quote; 3]) {
        3
    } else {
        1
    };
    let holes = sign.contains(['$', 'f', 'F']);
    let mut i = from + size;
    while i < b.len() {
        if b[i..].starts_with(&vec![quote; size]) {
            return i + size;
        }
        i = match b[i] {
            b'\\' if !sign.contains('@') => i + 2,
            b'{' if holes && b.get(i + 1) == Some(&b'{') => i + 2,
            b'{' if holes => hole_end(b, i),
            _ => i + 1,
        };
    }
    b.len()
}

/// The place after the `}` of a hole that opens at `from`.
fn hole_end(b: &[u8], from: usize) -> usize {
    let (mut i, mut depth) = (from, 0);
    while i < b.len() {
        match b[i] {
            b'{' => depth += 1,
            b'}' if depth == 1 => return i + 1,
            b'}' => depth -= 1,
            b'"' | b'\'' => {
                let sign = if matches!(b[i - 1], b'$' | b'f') {
                    "f"
                } else {
                    ""
                };
                i = string_end(b, i, sign);
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    b.len()
}

/// The commands of a shell. `power` is for PowerShell, which has its own rule for `\`, `{` and `(`.
fn shell(code: &str, power: bool) -> Vec<&'static str> {
    let b = code.as_bytes();
    let mut out = vec![""; b.len()];
    // True where the next word is a command.
    let mut command = true;
    let mut i = 0;
    while i < b.len() {
        let start = i;
        let free = i == 0 || b[i - 1].is_ascii_whitespace();
        let kind = match b[i] {
            b'#' if free => {
                i = line_end(b, i);
                "c"
            }
            b'"' => {
                i = shell_quote_end(b, i, power);
                command = false;
                "s"
            }
            b'\'' => {
                i = shell_text_end(b, i);
                command = false;
                "s"
            }
            b'$' if b.get(i + 1).is_some_and(|c| is_word(*c)) => {
                i = word_end(b, i + 1);
                if power && code[start..i].eq_ignore_ascii_case("$env") && b.get(i) == Some(&b':') {
                    i = word_end(b, i + 1);
                }
                command = false;
                "t"
            }
            // A `\` at the end of a line of `sh` joins it with the next one.
            b'\\' if !power => {
                i += if b.get(i + 1) == Some(&b'\n') { 2 } else { 1 };
                ""
            }
            b'\n' | b'|' | b';' | b'&' | b'(' => {
                i += 1;
                command = true;
                ""
            }
            b'{' | b'=' if power => {
                i += 1;
                command = true;
                ""
            }
            b'<' | b'>' | b')' | b'[' | b'-' if command => {
                i += 1;
                command = false;
                ""
            }
            c if command && is_word(c) => {
                i += b[i..]
                    .iter()
                    .take_while(|c| is_word(**c) || matches!(**c, b'-' | b'.' | b'/'))
                    .count();
                let word = &code[start..i];
                if !power && b.get(i) == Some(&b'=') {
                    // `NAME=value`. A command can follow it on the same line.
                    i += 1;
                    out[start..i - 1].fill("t");
                    i = shell_word_end(b, i, &mut out);
                    continue;
                } else if SHELL.contains(&word) {
                    command = !word.starts_with("for") && word != "export";
                    "k"
                } else if b[start].is_ascii_digit() {
                    command = false;
                    "n"
                } else {
                    command = false;
                    "f"
                }
            }
            c if is_word(c) => {
                i = word_end(b, i);
                let line = code[..start].rsplit(['\n', ';']).next().unwrap_or("");
                if &code[start..i] == "in" && line.starts_with("for ") {
                    "k"
                } else if power && free && c.is_ascii_digit() {
                    "n"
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

/// The place after the value of `NAME=value` in `sh`. It also marks the strings and the names in it.
fn shell_word_end(b: &[u8], from: usize, out: &mut [&'static str]) -> usize {
    let mut i = from;
    while i < b.len() && !b[i].is_ascii_whitespace() && !matches!(b[i], b';' | b'|' | b'&') {
        let start = i;
        let kind = match b[i] {
            b'"' => {
                i = shell_quote_end(b, i, false);
                "s"
            }
            b'\'' => {
                i = shell_text_end(b, i);
                "s"
            }
            b'$' if b.get(i + 1).is_some_and(|c| is_word(*c)) => {
                i = word_end(b, i + 1);
                "t"
            }
            _ => {
                i += 1;
                ""
            }
        };
        out[start..i].fill(kind);
    }
    i
}

/// The place after a string with `'` in a shell. Nothing in it has a meaning.
fn shell_text_end(b: &[u8], from: usize) -> usize {
    b[from + 1..]
        .iter()
        .position(|c| *c == b'\'')
        .map_or(b.len(), |n| from + n + 2)
}

/// The place after a string with `"` in a shell. A `$( )` in it is a command with its own strings.
fn shell_quote_end(b: &[u8], from: usize, power: bool) -> usize {
    let (mut i, mut depth) = (from + 1, 0);
    while i < b.len() {
        i = match b[i] {
            b'"' if depth == 0 => return i + 1,
            b'"' => shell_quote_end(b, i, power),
            b'\\' if !power => i + 2,
            b'`' if power => i + 2,
            b'$' if b.get(i + 1) == Some(&b'(') => {
                depth += 1;
                i + 2
            }
            b'(' if depth > 0 => {
                depth += 1;
                i + 1
            }
            b')' if depth > 0 => {
                depth -= 1;
                i + 1
            }
            _ => i + 1,
        };
    }
    b.len()
}

/// JSON and TOML. The name of a value is not a string here, so the two look different.
fn data(code: &str, toml: bool) -> Vec<&'static str> {
    let b = code.as_bytes();
    let mut out = vec![""; b.len()];
    let sign = if toml { b'=' } else { b':' };
    let is_name = |end: usize| b[end..].iter().find(|c| **c != b' ') == Some(&sign);
    let mut i = 0;
    while i < b.len() {
        let start = i;
        let kind = match b[i] {
            b'"' => {
                i = quote_end(b, i);
                if is_name(i) { "t" } else { "s" }
            }
            b'#' if toml => {
                i = line_end(b, i);
                "c"
            }
            b'[' if toml && (i == 0 || b[i - 1] == b'\n') => {
                i = line_end(b, i);
                "k"
            }
            c if is_word(c) => {
                i += b[i..]
                    .iter()
                    .take_while(|c| is_word(**c) || matches!(**c, b'-' | b'.' | b'+'))
                    .count();
                if is_name(i) {
                    "t"
                } else if c.is_ascii_digit() {
                    "n"
                } else {
                    "k"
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

/// Each line of Gherkin starts with a word that says what it is. Nothing in a doc string does.
fn gherkin(code: &str) -> Vec<&'static str> {
    let mut quote = None;
    lines(code, |line| {
        let text = line.trim();
        let mark = ["\"\"\"", "```"].into_iter().find(|m| text.starts_with(m));
        if quote.is_some() || mark.is_some() {
            if quote.is_none() {
                quote = mark;
            } else if quote == mark {
                quote = None;
            }
            return ("s", line.len());
        }
        let word = GHERKIN.iter().find(|w| text.starts_with(**w));
        match text.as_bytes().first() {
            Some(b'#') => ("c", line.len()),
            Some(b'@') => ("t", line.len()),
            _ => match word {
                Some(w) => ("k", line.len() - line.trim_start().len() + w.len()),
                None => ("", 0),
            },
        }
    })
}

/// A line that a change adds looks like a string, and a line that it takes away like a keyword.
fn diff(code: &str) -> Vec<&'static str> {
    // Before the first `@@` of a file, `---` and `+++` name the file.
    let mut hunk = false;
    lines(code, |line| {
        hunk = line.starts_with("@@") || hunk && !line.starts_with("diff ");
        let kind = match line.as_bytes().first() {
            Some(b'@') => "t",
            _ if !hunk => "c",
            Some(b'+') => "s",
            Some(b'-') => "k",
            _ => "",
        };
        (kind, line.len())
    })
}

/// Asks `kind` for each line: the class, and how many bytes of the line have it.
fn lines(code: &str, mut kind: impl FnMut(&str) -> (&'static str, usize)) -> Vec<&'static str> {
    let mut out = Vec::with_capacity(code.len());
    for line in code.split_inclusive('\n') {
        let (class, size) = kind(line.trim_end_matches('\n'));
        out.extend(std::iter::repeat_n(class, size));
        out.extend(std::iter::repeat_n("", line.len() - size));
    }
    out
}

fn line_end(b: &[u8], from: usize) -> usize {
    b[from..]
        .iter()
        .position(|c| *c == b'\n')
        .map_or(b.len(), |n| from + n)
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

    fn parts(code: &str) -> Vec<String> {
        parts_of("rust", code)
    }

    /// The parts of `code` that have a color, each with its class in front.
    fn parts_of(language: &str, code: &str) -> Vec<String> {
        let all = kinds(language, code).unwrap();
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
            for language in [
                "rust",
                "csharp",
                "python",
                "sh",
                "powershell",
                "json",
                "toml",
                "gherkin",
                "diff",
            ] {
                assert_eq!(kinds(language, open).unwrap().len(), open.len());
            }
        }
        assert_eq!(kinds("text", "if x"), None);
    }

    #[test]
    fn a_string_with_holes_is_one_string() {
        assert_eq!(
            parts_of(
                "csharp",
                "#region Bob's\nx => $\"{(n == 1 ? \"a\" : \"b\")} /* c\"; // d"
            ),
            [
                "c:#region Bob's",
                "s:$\"{(n == 1 ? \"a\" : \"b\")} /* c\"",
                "c:// d"
            ]
        );
        assert_eq!(
            parts_of(
                "python",
                "t = f\"{d[\"a\"]} {{ {s:>{w}}\" # e\nclass A(B): def go(\"\"\"x\"y\"\"\")"
            ),
            [
                "s:f\"{d[\"a\"]} {{ {s:>{w}}\"",
                "c:# e",
                "k:class",
                "t:A",
                "t:B",
                "k:def",
                "f:go",
                "s:\"\"\"x\"y\"\"\""
            ]
        );
    }

    #[test]
    fn a_command_is_where_a_command_can_be() {
        assert_eq!(
            parts_of(
                "sh",
                "id=a/$b cut -d '#' \\\n x$id \"$(f \"g\")\" | y-z a#b && w # q\nfor f in *; do e; done"
            ),
            [
                "t:id",
                "t:$b",
                "f:cut",
                "s:'#'",
                "t:$id",
                "s:\"$(f \"g\")\"",
                "f:y-z",
                "f:w",
                "c:# q",
                "k:for",
                "k:in",
                "k:do",
                "f:e",
                "k:done"
            ]
        );
        assert_eq!(
            parts_of(
                "powershell",
                "$env:A = 1; $p = Get-It \"$PWD\\\" -No; while (-not $p.B) { go 1MB a2 }"
            ),
            [
                "t:$env:A",
                "n:1",
                "t:$p",
                "f:Get-It",
                "s:\"$PWD\\\"",
                "k:while",
                "t:$p",
                "f:go",
                "n:1MB"
            ]
        );
    }

    #[test]
    fn data_and_lines_have_their_kinds() {
        assert_eq!(
            parts_of("json", r#"{"a": ["b:", -1.5, true]}"#),
            ["t:\"a\"", "s:\"b:\"", "n:1.5", "k:true"]
        );
        assert_eq!(
            parts_of("toml", "[a.b]\nc-d = { e = \"f\", g = false } # h"),
            [
                "k:[a.b]", "t:c-d", "t:e", "s:\"f\"", "t:g", "k:false", "c:# h"
            ]
        );
        assert_eq!(
            parts_of(
                "gherkin",
                "@a\nScenario: b\n  Given c\n\"\"\"\nThen\n\"\"\"\n"
            ),
            [
                "t:@a",
                "k:Scenario:",
                "k:  Given ",
                "s:\"\"\"",
                "s:Then",
                "s:\"\"\""
            ]
        );
        assert_eq!(
            parts_of("diff", "--- a\n+++ b\n@@ 1\n--- c\n+d\n e\n"),
            ["c:--- a", "c:+++ b", "t:@@ 1", "k:--- c", "s:+d"]
        );
    }
}
