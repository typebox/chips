//! The text of a document, as chips reads it. A paragraph is a run of lines, and chips cuts it
//! into words. A part that chips does not look at, such as a block of code, is left out.

use std::collections::HashMap;

/// A character with the number of its line. `None` is a part that chips leaves out.
pub type Item = Option<(char, usize)>;

/// One token of a paragraph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    /// A word, as it is written, its folded form for the comparison, and the number of its line.
    Word {
        text: String,
        key: String,
        line: usize,
    },
    /// A space, a tab or a line end. It separates two words.
    Space,
    /// Any other character, or a part that is left out.
    Other,
}

/// The lines of `text`, without their line ends. A line ends with `\n` or with `\r\n`, and a `\r`
/// alone is a part of the line.
pub fn lines(text: &str) -> Vec<&str> {
    text.split_inclusive('\n')
        .map(|piece| match piece.strip_suffix('\n') {
            Some(line) => line.strip_suffix('\r').unwrap_or(line),
            None => piece,
        })
        .collect()
}

/// Whether `c` is a character of a word: `A` to `Z`, `a` to `z`, `0` to `9`, or a character from
/// U+00C0 on, except those from U+2000 to U+206F.
pub fn is_word(c: char) -> bool {
    let n = c as u32;
    c.is_ascii_alphanumeric() || (n >= 0xC0 && !(0x2000..=0x206F).contains(&n))
}

/// The form of a word that is compared: `A` to `Z` become `a` to `z`, and no other character
/// changes.
pub fn fold(word: &str) -> String {
    word.to_ascii_lowercase()
}

/// Whether the line is empty for chips: it has no character but spaces and tabs.
pub fn is_blank(line: &str) -> bool {
    line.chars().all(|c| c == ' ' || c == '\t')
}

/// Cuts the items of a paragraph into tokens. A word is a run of word characters, and a `-` is a
/// part of it when a word character comes before and after it.
pub fn tokens(items: &[Item]) -> Vec<Tok> {
    let at = |i: usize| items.get(i).copied().flatten().map(|(c, _)| c);
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(item) = items.get(i).copied() {
        match item {
            Some((c, line)) if is_word(c) => {
                let mut text = String::from(c);
                i += 1;
                loop {
                    match at(i) {
                        Some(d) if is_word(d) => text.push(d),
                        Some('-') if at(i + 1).is_some_and(is_word) => text.push('-'),
                        _ => break,
                    }
                    i += 1;
                }
                let key = fold(&text);
                out.push(Tok::Word { text, key, line });
            }
            Some((' ' | '\t' | '\n', _)) => {
                if out.last() != Some(&Tok::Space) {
                    out.push(Tok::Space);
                }
                i += 1;
            }
            _ => {
                out.push(Tok::Other);
                i += 1;
            }
        }
    }
    out
}

/// Leaves out the parts of a paragraph that chips does not look at: code between backticks, the
/// target of a link, and an address. The scan goes from left to right, so the part that starts
/// first counts. Each character that is left out is `None`.
pub fn hide(chars: &[(char, usize)]) -> Vec<Item> {
    let n = chars.len();
    // The starts of the runs of backticks, by their length, and the positions of each `)`.
    let mut runs: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut closes = Vec::new();
    let mut i = 0;
    while i < n {
        match chars[i].0 {
            '`' => {
                let start = i;
                while i < n && chars[i].0 == '`' {
                    i += 1;
                }
                runs.entry(i - start).or_default().push(start);
            }
            ')' => {
                closes.push(i);
                i += 1;
            }
            _ => i += 1,
        }
    }
    let mut out = Vec::with_capacity(n);
    let mut i = 0;
    while i < n {
        let (c, _) = chars[i];
        let end = if c == '`' {
            let k = chars[i..].iter().take_while(|x| x.0 == '`').count();
            let same = runs.get(&k).map_or(&[][..], Vec::as_slice);
            // The next run of as many backticks closes the code. A run with no close is text.
            match same.get(same.partition_point(|&s| s < i + k)) {
                Some(&s) => s + k,
                None => {
                    out.extend(chars[i..i + k].iter().map(|x| Some(*x)));
                    i += k;
                    continue;
                }
            }
        } else if c == ']' && chars.get(i + 1).is_some_and(|x| x.0 == '(') {
            match closes.get(closes.partition_point(|&p| p < i + 2)) {
                Some(&p) => p + 1,
                None => {
                    out.push(Some(chars[i]));
                    i += 1;
                    continue;
                }
            }
        } else if starts_address(chars, i) {
            let mut j = i;
            while j < n && !matches!(chars[j].0, ' ' | '\t' | '\n') {
                j += 1;
            }
            j
        } else {
            out.push(Some(chars[i]));
            i += 1;
            continue;
        };
        out.extend((i..end).map(|_| None));
        i = end;
    }
    out
}

/// Whether an address starts at `i`: `http://` or `https://`, in small letters.
fn starts_address(chars: &[(char, usize)], i: usize) -> bool {
    ["http://", "https://"].iter().any(|prefix| {
        prefix
            .chars()
            .enumerate()
            .all(|(k, p)| chars.get(i + k).is_some_and(|x| x.0 == p))
    })
}

/// The tokens of a paragraph, given as its lines with their numbers. Each line but the last ends
/// with a line end.
pub fn paragraph_tokens(paragraph: &[(usize, &str)]) -> Vec<Tok> {
    let mut chars = Vec::new();
    for (k, (line, text)) in paragraph.iter().enumerate() {
        chars.extend(text.chars().map(|c| (c, *line)));
        if k + 1 < paragraph.len() {
            chars.push(('\n', *line));
        }
    }
    tokens(&hide(&chars))
}

/// The paragraphs of a document, each as its lines with their numbers. The title of a header is
/// a paragraph of its own, and so is each line that starts with `#`. An empty line, a block of
/// code and the end of the file end a paragraph.
pub fn paragraphs(text: &str) -> Vec<Vec<(usize, &str)>> {
    let lines = lines(text);
    let mut out = Vec::new();
    let mut start = 0;
    if lines.first() == Some(&"---")
        && let Some(end) = lines
            .iter()
            .skip(1)
            .position(|l| *l == "---")
            .map(|p| p + 1)
    {
        for (i, line) in lines.iter().enumerate().take(end).skip(1) {
            if let Some(title) = line.strip_prefix("title:") {
                out.push(vec![(i + 1, title)]);
            }
        }
        start = end + 1;
    }
    let mut para = Vec::new();
    let mut i = start;
    while i < lines.len() {
        let line = lines[i];
        if let Some((mark, len)) = fence(line) {
            flush(&mut para, &mut out);
            i += 1;
            while i < lines.len() && !closes(lines[i], mark, len) {
                i += 1;
            }
        } else if is_blank(line) {
            flush(&mut para, &mut out);
        } else if line.starts_with('#') {
            flush(&mut para, &mut out);
            out.push(vec![(i + 1, line)]);
        } else {
            para.push((i + 1, line));
        }
        i += 1;
    }
    flush(&mut para, &mut out);
    out
}

/// Moves a paragraph that has lines into `out`.
fn flush<'a>(para: &mut Vec<(usize, &'a str)>, out: &mut Vec<Vec<(usize, &'a str)>>) {
    if !para.is_empty() {
        out.push(std::mem::take(para));
    }
}

/// The mark and the number of marks of a line that opens a block of code: three or more
/// backticks with no other backtick after them, or three or more `~`. Spaces and tabs can come
/// before the marks.
fn fence(line: &str) -> Option<(char, usize)> {
    let t = line.trim_start_matches([' ', '\t']);
    let mark = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = t.chars().take_while(|c| *c == mark).count();
    if len < 3 || (mark == '`' && t[len..].contains('`')) {
        return None;
    }
    Some((mark, len))
}

/// Whether a line closes a block that was opened with `len` marks of `mark`: only the marks, as
/// many as the opening or more, with spaces and tabs around them.
fn closes(line: &str, mark: char, len: usize) -> bool {
    let t = line.trim_matches([' ', '\t']);
    t.len() >= len && t.chars().all(|c| c == mark)
}
