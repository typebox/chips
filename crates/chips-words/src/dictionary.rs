//! The terms of the dictionary: the words of each term and of each wrong word, read from its
//! file, and a trie that finds the longest of them at each word of a text.

use crate::text::{Item, Tok, fold, is_blank, lines, tokens};
use std::collections::HashMap;

/// The reason for a line that is not right, and its number. `None` is a file with no line to
/// blame.
pub type Refusal = (Option<usize>, &'static str);

/// A term or a wrong word: its folded words, and the words as the file writes them, with one space
/// between them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phrase {
    /// The words in their folded form, for the comparison.
    pub key: Vec<String>,
    /// The words as the file writes them, for a message.
    pub display: String,
}

/// A term of the dictionary, read from its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    /// The term itself.
    pub term: Phrase,
    /// Each wrong word of the term.
    pub wrong: Vec<Phrase>,
}

/// What a word of a text means: the term, and the wrong word when the word is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    /// The wrong word as the dictionary writes it, or `None` when the word is a term.
    pub wrong: Option<String>,
    /// The term, as the dictionary writes it.
    pub term: String,
}

/// The words of `text` when they are one or more words, with spaces, tabs or line ends between
/// them. It is `None` for any other text.
pub fn phrase(text: &str) -> Option<Phrase> {
    let items: Vec<Item> = text.chars().map(|c| Some((c, 0))).collect();
    let toks = tokens(&items);
    if !matches!(toks.first(), Some(Tok::Word { .. }))
        || !matches!(toks.last(), Some(Tok::Word { .. }))
    {
        return None;
    }
    let (mut key, mut shown) = (Vec::new(), Vec::new());
    for tok in &toks {
        match tok {
            Tok::Word { text, .. } => {
                key.push(fold(text));
                shown.push(text.as_str());
            }
            Tok::Space => {}
            Tok::Other => return None,
        }
    }
    Some(Phrase {
        key,
        display: shown.join(" "),
    })
}

/// The term of a line `term: <term>`, when the line is right.
fn term_of(line: &str) -> Option<Phrase> {
    let value = line.strip_prefix("term:")?.strip_prefix(' ')?;
    phrase(value.trim_matches([' ', '\t']))
}

/// Reads the file of a term. The file has a header with one line `term:`, and then a paragraph
/// that starts with `**Do not use:**` and gives the wrong words, with a comma between them.
///
/// # Errors
///
/// The line that is not right, with its reason. The first such line in the file gives the reason.
pub fn read_term(text: &str) -> Result<Term, Refusal> {
    let lines = lines(text);
    if lines.first() != Some(&"---") {
        return Err((Some(1), "the first line is not ---"));
    }
    let Some(end) = lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| **line == "---")
        .map(|(i, _)| i)
    else {
        return Err((None, "the header does not end with ---"));
    };
    let found: Vec<(usize, &str)> = lines[1..end]
        .iter()
        .enumerate()
        .map(|(i, line)| (i + 2, *line))
        .filter(|(_, line)| line.starts_with("term:"))
        .collect();
    let bad_term = "the term line is not term: and a word";
    let term = match found.as_slice() {
        [] => return Err((None, "the header has no term line")),
        [(n, line)] => term_of(line).ok_or((Some(*n), bad_term))?,
        [(n, line), (m, _), ..] => {
            term_of(line).ok_or((Some(*n), bad_term))?;
            return Err((Some(*m), "the header has a second term line"));
        }
    };

    // Each paragraph that starts with the mark, with its number and the text after the mark.
    let mut paragraphs: Vec<(usize, String)> = Vec::new();
    let mut current: Option<(usize, String)> = None;
    let mut seen = false;
    for (i, line) in lines.iter().enumerate().skip(end + 1) {
        if is_blank(line) {
            paragraphs.extend(current.take());
        } else if line.starts_with("**Do not use") {
            if seen {
                return Err((Some(i + 1), "a term has one paragraph of wrong words"));
            }
            seen = true;
            let rest = line
                .strip_prefix("**Do not use:**")
                .filter(|rest| rest.is_empty() || rest.starts_with(' '));
            let Some(rest) = rest else {
                return Err((Some(i + 1), "the mark is not **Do not use:** and a space"));
            };
            current = Some((i + 1, rest.to_string()));
        } else if let Some((_, text)) = current.as_mut() {
            text.push('\n');
            text.push_str(line);
        }
    }
    paragraphs.extend(current);

    let mut wrong = Vec::new();
    for (start, text) in paragraphs {
        for item in text.split(',') {
            let item = item.trim_matches([' ', '\t', '\n']);
            wrong.push(phrase(item).ok_or((Some(start), "a wrong word is not one or more words"))?);
        }
    }
    Ok(Term { term, wrong })
}

/// A trie of words: the path of the folded words of each term and wrong word leads to its hit.
#[derive(Default)]
pub struct Trie {
    next: HashMap<String, Trie>,
    hit: Option<Hit>,
}

impl Trie {
    /// Adds a phrase with its meaning.
    pub fn insert(&mut self, key: &[String], hit: Hit) {
        let mut node = self;
        for word in key {
            node = node.next.entry(word.clone()).or_default();
        }
        node.hit = Some(hit);
    }

    /// The longest phrase that starts at the token `start`, with the index of its last token and
    /// its hit. The words of a phrase are separated by spaces only.
    pub fn longest(&self, toks: &[Tok], start: usize) -> Option<(usize, &Hit)> {
        let mut node = self;
        let mut best = None;
        let mut at = start;
        while let Some(Tok::Word { text, .. }) = toks.get(at) {
            let Some(child) = node.next.get(&fold(text)) else {
                break;
            };
            node = child;
            if let Some(hit) = &node.hit {
                best = Some((at, hit));
            }
            match (toks.get(at + 1), toks.get(at + 2)) {
                (Some(Tok::Space), Some(Tok::Word { .. })) => at += 2,
                _ => break,
            }
        }
        best
    }
}

/// Each wrong word in the tokens of a paragraph, from left to right, with its line, the wrong word
/// and its term. A longer term or wrong word that starts at the same word wins.
pub fn wrong_words(toks: &[Tok], trie: &Trie) -> Vec<(usize, String, String)> {
    let mut found = Vec::new();
    let mut t = 0;
    while t < toks.len() {
        match (&toks[t], trie.longest(toks, t)) {
            (Tok::Word { line, .. }, Some((end, hit))) => {
                if let Some(wrong) = &hit.wrong {
                    found.push((*line, wrong.clone(), hit.term.clone()));
                }
                t = end + 1;
            }
            _ => t += 1,
        }
    }
    found
}
