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

/// The symbol of a space between two words of a phrase.
const SPACE: u32 = 0;
/// The symbol of a word that no phrase has. No edge of the trie has it.
const UNKNOWN: u32 = u32::MAX;
/// The symbol of any other token of a paragraph. No edge of the trie has it.
const OTHER: u32 = u32::MAX - 1;

/// Builds a [`Trie`]. Each phrase is read from its last word to its first, so that the trie of
/// the phrases finds, at each token of a text, the longest phrase that ends there.
pub struct TrieBuilder {
    /// The symbol of each word, from 1 on.
    vocab: HashMap<String, u32>,
    /// The child of each node, by its parent and its symbol.
    children: HashMap<(u32, u32), u32>,
    /// For each node: its depth in symbols, and the hit of the phrase that ends there.
    nodes: Vec<(u32, Option<u32>)>,
    /// The hits, each one for one term or wrong word.
    hits: Vec<Hit>,
}

impl TrieBuilder {
    /// An empty builder, with only the root.
    pub fn new() -> Self {
        Self {
            vocab: HashMap::new(),
            children: HashMap::new(),
            nodes: vec![(0, None)],
            hits: Vec::new(),
        }
    }

    /// Adds a phrase with its meaning. A phrase is one or more words, and a space goes between
    /// two words of it.
    pub fn insert(&mut self, key: &[String], hit: Hit) {
        let mut symbols = Vec::with_capacity(2 * key.len());
        for (i, word) in key.iter().enumerate() {
            if i > 0 {
                symbols.push(SPACE);
            }
            let next = self.vocab.len() as u32 + 1;
            let sym = match self.vocab.get(word) {
                Some(&sym) => sym,
                None => {
                    self.vocab.insert(word.clone(), next);
                    next
                }
            };
            symbols.push(sym);
        }
        let mut node = 0;
        for &sym in symbols.iter().rev() {
            node = match self.children.get(&(node, sym)) {
                Some(&child) => child,
                None => {
                    let child = self.nodes.len() as u32;
                    let depth = self.nodes[node as usize].0 + 1;
                    self.nodes.push((depth, None));
                    self.children.insert((node, sym), child);
                    child
                }
            };
        }
        self.nodes[node as usize].1 = Some(self.hits.len() as u32);
        self.hits.push(hit);
    }

    /// Freezes the trie. Its edges are sorted, and each node gets the link to the longest suffix
    /// of it that is a node too, so that a text is read in one walk.
    pub fn build(self) -> Trie {
        let n = self.nodes.len();
        let mut edges: Vec<(u32, u32, u32)> = self
            .children
            .into_iter()
            .map(|((parent, sym), child)| (parent, sym, child))
            .collect();
        edges.sort_unstable();
        let mut first = vec![0u32; n + 1];
        for &(parent, _, _) in &edges {
            first[parent as usize + 1] += 1;
        }
        for i in 0..n {
            first[i + 1] += first[i];
        }
        let edges = edges
            .into_iter()
            .map(|(_, sym, child)| (sym, child))
            .collect();
        let best = self
            .nodes
            .iter()
            .map(|&(depth, hit)| hit.map(|hit| (depth, hit)))
            .collect();
        let mut trie = Trie {
            vocab: self.vocab,
            first,
            edges,
            fail: vec![0; n],
            best,
            hits: self.hits,
        };
        // Breadth first, so that the link of a node is final before the node itself is read.
        let mut queue = vec![0u32];
        let mut head = 0;
        while head < queue.len() {
            let parent = queue[head];
            head += 1;
            for k in trie.first[parent as usize]..trie.first[parent as usize + 1] {
                let (sym, child) = trie.edges[k as usize];
                let link = if parent == 0 {
                    0
                } else {
                    let mut f = trie.fail[parent as usize];
                    loop {
                        if let Some(next) = trie.goto(f, sym) {
                            break next;
                        }
                        if f == 0 {
                            break 0;
                        }
                        f = trie.fail[f as usize];
                    }
                };
                trie.fail[child as usize] = link;
                if trie.best[child as usize].is_none() {
                    trie.best[child as usize] = trie.best[link as usize];
                }
                queue.push(child);
            }
        }
        trie
    }
}

impl Default for TrieBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// The phrases of the dictionary, as a trie that reads each token of a text once. The phrases are
/// read from their last word to their first, so at each token it knows the phrases that start
/// there. The nodes sit in lists and refer to each other by their index, so a long phrase is no
/// deep recursion, also when the trie is dropped.
pub struct Trie {
    /// The symbol of each word of a phrase.
    vocab: HashMap<String, u32>,
    /// The edges of each node: the node `n` has `edges[first[n]..first[n + 1]]`, sorted by symbol.
    first: Vec<u32>,
    /// Each edge: its symbol and the child that it leads to.
    edges: Vec<(u32, u32)>,
    /// The longest proper suffix of each node that is a node too.
    fail: Vec<u32>,
    /// For each node: the depth and the hit of the longest phrase that ends at it or at a node on
    /// its links.
    best: Vec<Option<(u32, u32)>>,
    /// The hits, by their index.
    hits: Vec<Hit>,
}

impl Trie {
    /// The child of `node` by `sym`, when there is one.
    fn goto(&self, node: u32, sym: u32) -> Option<u32> {
        let (lo, hi) = (
            self.first[node as usize] as usize,
            self.first[node as usize + 1] as usize,
        );
        let edges = &self.edges[lo..hi];
        edges
            .binary_search_by_key(&sym, |edge| edge.0)
            .ok()
            .map(|i| edges[i].1)
    }

    /// The symbol of a token. A word that no phrase has is `UNKNOWN`.
    fn symbol(&self, tok: &Tok) -> u32 {
        match tok {
            Tok::Word { key, .. } => self.vocab.get(key).copied().unwrap_or(UNKNOWN),
            Tok::Space => SPACE,
            Tok::Other => OTHER,
        }
    }

    /// For each token, the longest phrase that starts at it: the index of the token where the
    /// phrase ends, and its hit. A token that starts no phrase has `None`.
    pub fn longest_starts(&self, toks: &[Tok]) -> Vec<Option<(usize, &Hit)>> {
        let n = toks.len();
        let mut starts = vec![None; n];
        let mut node = 0;
        // The walk goes from the last token to the first, so the node after a token is the
        // longest phrase that starts at the token.
        for s in (0..n).rev() {
            let sym = self.symbol(&toks[s]);
            loop {
                if let Some(next) = self.goto(node, sym) {
                    node = next;
                    break;
                }
                if node == 0 {
                    break;
                }
                node = self.fail[node as usize];
            }
            if let Some((depth, hit)) = self.best[node as usize] {
                starts[s] = Some((s + depth as usize - 1, &self.hits[hit as usize]));
            }
        }
        starts
    }
}

/// Each wrong word in the tokens of a paragraph, from left to right, with its line, the wrong word
/// and its term. A longer term or wrong word that starts at the same word wins, and the walk goes
/// on after the word that ends it.
pub fn wrong_words(toks: &[Tok], trie: &Trie) -> Vec<(usize, String, String)> {
    let starts = trie.longest_starts(toks);
    let mut found = Vec::new();
    let mut t = 0;
    while t < toks.len() {
        match (&toks[t], starts[t]) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::{Item, tokens};

    /// A random number generator with a fixed start, so that each run has the same inputs.
    struct Lcg(u64);

    impl Lcg {
        /// A number from 0 to `n - 1`.
        fn below(&mut self, n: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((self.0 >> 33) % n as u64) as usize
        }
    }

    /// Whether the phrase `key` is at token `t`, with a space token between two of its words.
    fn matches_at(toks: &[Tok], t: usize, key: &[String]) -> bool {
        key.iter().enumerate().all(|(i, word)| {
            let at = t + 2 * i;
            matches!(toks.get(at), Some(Tok::Word { key, .. }) if key == word)
                && (i + 1 == key.len() || matches!(toks.get(at + 1), Some(Tok::Space)))
        })
    }

    /// The slow way: at each word, test each phrase, and take the longest one that matches.
    fn plain(toks: &[Tok], phrases: &[(Vec<String>, Hit)]) -> Vec<(usize, String, String)> {
        let mut found = Vec::new();
        let mut t = 0;
        while t < toks.len() {
            let mut best: Option<(usize, &Hit)> = None;
            if matches!(toks[t], Tok::Word { .. }) {
                for (key, hit) in phrases {
                    let end = t + 2 * key.len() - 2;
                    if matches_at(toks, t, key) && best.is_none_or(|(e, _)| end > e) {
                        best = Some((end, hit));
                    }
                }
            }
            match best {
                Some((end, hit)) => {
                    if let (Tok::Word { line, .. }, Some(wrong)) = (&toks[t], &hit.wrong) {
                        found.push((*line, wrong.clone(), hit.term.clone()));
                    }
                    t = end + 1;
                }
                None => t += 1,
            }
        }
        found
    }

    #[test]
    fn the_trie_finds_what_the_plain_way_finds() {
        let mut rng = Lcg(14);
        let letters = ['a', 'b', 'c'];
        for _ in 0..2000 {
            let mut builder = TrieBuilder::new();
            let mut phrases: Vec<(Vec<String>, Hit)> = Vec::new();
            for i in 0..1 + rng.below(30) {
                let key: Vec<String> = (0..1 + rng.below(4))
                    .map(|_| letters[rng.below(3)].to_string())
                    .collect();
                if phrases.iter().any(|(k, _)| *k == key) {
                    continue;
                }
                let wrong = (rng.below(2) == 0).then(|| key.join(" "));
                let hit = Hit {
                    wrong,
                    term: format!("T{i}"),
                };
                builder.insert(&key, hit.clone());
                phrases.push((key, hit));
            }
            let trie = builder.build();
            let chars = [
                'a', 'b', 'c', 'a', 'b', 'c', ' ', ' ', '\t', '\n', ',', '-', 'A',
            ];
            let mut line = 1;
            let items: Vec<Item> = (0..rng.below(80))
                .map(|_| {
                    let c = chars[rng.below(chars.len())];
                    if c == '\n' {
                        line += 1;
                    }
                    Some((c, line))
                })
                .collect();
            let toks = tokens(&items);
            assert_eq!(wrong_words(&toks, &trie), plain(&toks, &phrases));
        }
    }
}
