//! The terms of the dictionary: the words of each term and of each wrong word, read from its
//! file, and a trie that finds the longest of them at each word of a text.

use crate::text::{Item, Tok, lines, tokens};
use chips_core::Refusal;
use std::collections::HashMap;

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
            Tok::Word { text, key: k, .. } => {
                key.push(k.clone());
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

/// The term of a line `term: <term>`, when the line is right. The value needs one space after the
/// mark, and only spaces at its end count as no word, so a tab next to the term is refused.
fn term_of(line: &str) -> Option<Phrase> {
    let value = line.strip_prefix("term:")?.strip_prefix(' ')?;
    phrase(value.trim_matches(' '))
}

/// A refusal of the line `line`, with its reason.
fn at(line: usize, reason: &'static str) -> Refusal {
    Refusal::Line { line, reason }
}

/// Reads the file of a term. The file has a header with one line `term:`, and then a paragraph
/// that starts with `**Do not use:**` and gives the wrong words, with a comma between them.
///
/// # Errors
///
/// The refusal for the first problem that the reading meets, with the number of its line when a
/// line is to blame.
pub fn read_term(text: &str) -> Result<Term, Refusal> {
    let lines = lines(text);
    if lines.first() != Some(&"---") {
        return Err(at(1, "the first line is not ---"));
    }
    let Some(end) = lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| **line == "---")
        .map(|(i, _)| i)
    else {
        return Err(Refusal::Document("the header does not end with ---"));
    };
    let found: Vec<(usize, &str)> = lines[1..end]
        .iter()
        .enumerate()
        .map(|(i, line)| (i + 2, *line))
        .filter(|(_, line)| line.starts_with("term:"))
        .collect();
    let bad_term = "the term line is not term: and words";
    let term = match found.as_slice() {
        [] => return Err(Refusal::Document("the header has no term line")),
        [(n, line)] => term_of(line).ok_or(at(*n, bad_term))?,
        [(n, line), (m, _), ..] => {
            term_of(line).ok_or(at(*n, bad_term))?;
            return Err(at(*m, "the header has a second term line"));
        }
    };

    // The paragraph of wrong words: its first line, and the text after the mark and the lines
    // that follow it, up to an empty line.
    let mut paragraph: Option<(usize, String)> = None;
    let mut open = false;
    let mut seen = false;
    for (i, line) in lines.iter().enumerate().skip(end + 1) {
        if line.chars().all(|c| c == ' ' || c == '\t') {
            open = false;
        } else if line.starts_with("**Do not use") {
            if seen {
                return Err(at(i + 1, "a term has one paragraph of wrong words"));
            }
            seen = true;
            let rest = line
                .strip_prefix("**Do not use:**")
                .filter(|rest| rest.is_empty() || rest.starts_with(' '));
            let Some(rest) = rest else {
                return Err(at(i + 1, "the mark is not **Do not use:** and a space"));
            };
            paragraph = Some((i + 1, rest.to_string()));
            open = true;
        } else if let (true, Some((_, text))) = (open, paragraph.as_mut()) {
            text.push('\n');
            text.push_str(line);
        }
    }

    let mut wrong = Vec::new();
    if let Some((start, text)) = paragraph {
        for item in text.split(',') {
            let item = item.trim_matches([' ', '\t', '\n']);
            wrong.push(phrase(item).ok_or(at(start, "a wrong word is not one or more words"))?);
        }
    }
    Ok(Term { term, wrong })
}

/// A trie of words: the path of the folded words of each term and wrong word leads to its hit.
/// The nodes sit in one list and refer to each other by their index, so that a deep trie is not a
/// deep recursion, also when it is dropped.
#[derive(Default)]
pub struct Trie {
    nodes: Vec<Node>,
}

/// A node of the trie: its children by word, and the hit of the phrase that ends here.
#[derive(Default)]
struct Node {
    next: HashMap<String, usize>,
    hit: Option<Hit>,
}

impl Trie {
    /// Adds a phrase with its meaning.
    pub fn insert(&mut self, key: &[String], hit: Hit) {
        if self.nodes.is_empty() {
            self.nodes.push(Node::default());
        }
        let mut at = 0;
        for word in key {
            at = match self.nodes[at].next.get(word) {
                Some(&child) => child,
                None => {
                    self.nodes.push(Node::default());
                    let child = self.nodes.len() - 1;
                    self.nodes[at].next.insert(word.clone(), child);
                    child
                }
            };
        }
        self.nodes[at].hit = Some(hit);
    }

    /// The longest phrase that starts at the token `start`, with the index of its last token and
    /// its hit. The words of a phrase are separated by spaces only.
    pub fn longest(&self, toks: &[Tok], start: usize) -> Option<(usize, &Hit)> {
        if self.nodes.is_empty() {
            return None;
        }
        let mut node = 0;
        let mut best = None;
        let mut at = start;
        while let Some(Tok::Word { key, .. }) = toks.get(at) {
            let Some(&child) = self.nodes[node].next.get(key) else {
                break;
            };
            node = child;
            if let Some(hit) = &self.nodes[node].hit {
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
