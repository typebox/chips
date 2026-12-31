//! The command `chips words <folder>`: names each word that the dictionary in `docs/dictionary`
//! does not want. It looks in each requirement, each decision and each lens below `docs`.
//!
//! The answer is yes when no word is wrong, and no when some are. When a file is refused, there is
//! no answer, and the command names each refused file. `chips gate` never runs this command.

mod dictionary;
mod text;

use chips_core::{MAX_LEN, entry_named, file_bytes, walk_tree};
use chips_find::Document;
use chips_plugin::{Exit, Plugin, report};
use dictionary::{Hit, Term, Trie};
use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The plugin of `chips words`.
pub struct Words;

impl Plugin for Words {
    fn name(&self) -> &'static str {
        "words"
    }

    fn summary(&self) -> &'static str {
        "Name each word that the dictionary does not want"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: chips words <folder>\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder] = args else {
            writeln!(err, "chips: usage: chips words <folder>")?;
            return Ok(Exit::Usage);
        };
        match check(Path::new(folder)) {
            Err(lines) => report(err, &lines),
            Ok(found) if found.lines.is_empty() => {
                writeln!(
                    out,
                    "documents: {}\nterms: {}",
                    found.documents, found.terms
                )?;
                Ok(Exit::Pass)
            }
            Ok(found) => {
                for line in &found.lines {
                    writeln!(err, "{line}")?;
                }
                Ok(Exit::Fail)
            }
        }
    }
}

/// What chips found in a folder that it could read: the counts, and a line for each wrong word.
struct Found {
    documents: usize,
    terms: usize,
    lines: Vec<String>,
}

/// Checks the folder and looks for the wrong words in it.
///
/// # Errors
///
/// The lines for standard error, when chips refuses a file or the dictionary, or has no list of
/// documents. Nothing is looked for then.
fn check(folder: &Path) -> Result<Found, Vec<String>> {
    let documents = chips_find::documents(folder)?;
    let mut refused: Vec<(String, String)> = Vec::new();
    let terms = read_terms(folder, &mut refused);
    let mut texts = Vec::new();
    for doc in &documents {
        match read_text(doc) {
            Ok(text) => texts.push((doc.path.as_str(), text)),
            Err(line) => refused.push((doc.path.clone(), line)),
        }
    }
    if !refused.is_empty() {
        refused.sort_by(|a, b| a.0.cmp(&b.0));
        return Err(refused.into_iter().map(|(_, line)| line).collect());
    }

    let mut trie = Trie::default();
    for term in &terms {
        trie.insert(
            &term.term.key,
            Hit {
                wrong: None,
                term: term.term.display.clone(),
            },
        );
        for wrong in &term.wrong {
            let hit = Hit {
                wrong: Some(wrong.display.clone()),
                term: term.term.display.clone(),
            };
            trie.insert(&wrong.key, hit);
        }
    }
    let mut lines = Vec::new();
    for (path, body) in &texts {
        for paragraph in text::paragraphs(body) {
            let toks = text::paragraph_tokens(&paragraph);
            for (line, wrong, term) in dictionary::wrong_words(&toks, &trie) {
                lines.push(format!("{path}:{line}: {wrong}: write {term}"));
            }
        }
    }
    Ok(Found {
        documents: documents.len(),
        terms: terms.len(),
        lines,
    })
}

/// Reads each term of `docs/dictionary`. The files that are refused go to `refused`, and so does
/// the folder itself when it has no term. A word that is in two terms, or in one term two times,
/// refuses each of those files.
fn read_terms(folder: &Path, refused: &mut Vec<(String, String)>) -> Vec<Term> {
    const DICTIONARY: &str = "docs/dictionary";
    let dict = match entry_named(&folder.join("docs"), "dictionary") {
        Ok(Some(path)) if path.is_dir() => path,
        Ok(_) => {
            let reason = "there is no folder docs/dictionary";
            refused.push((DICTIONARY.to_string(), format!("{DICTIONARY}: {reason}")));
            return Vec::new();
        }
        Err(e) => {
            let reason = format!("cannot read the folder: {e}");
            refused.push((DICTIONARY.to_string(), format!("{DICTIONARY}: {reason}")));
            return Vec::new();
        }
    };
    let tree = walk_tree(&dict, DICTIONARY);
    refused.extend(tree.wrong);
    let mut any = false;
    let mut found: Vec<(String, Term)> = Vec::new();
    for file in tree.files {
        let name = file.name.as_str();
        let top = file
            .rel
            .strip_prefix("docs/dictionary/")
            .is_some_and(|n| !n.contains('/'));
        if !top || !name.ends_with(".md") {
            let line = format!(
                "{}: is not a term, and a term is a .md file in docs/dictionary",
                file.rel
            );
            refused.push((file.rel, line));
            continue;
        }
        if name == "README.md" {
            continue;
        }
        any = true;
        match read_term(&file.rel, &file.disk) {
            Ok(term) => found.push((file.rel, term)),
            Err(line) => refused.push((file.rel, line)),
        }
    }
    if !any {
        let reason = "there is no term in this folder";
        refused.push((DICTIONARY.to_string(), format!("{DICTIONARY}: {reason}")));
    }
    // A word with two meanings refuses each term that has it.
    let mut count: HashMap<String, usize> = HashMap::new();
    for (_, term) in &found {
        for phrase in std::iter::once(&term.term).chain(&term.wrong) {
            *count.entry(phrase.key.join(" ")).or_default() += 1;
        }
    }
    let mut terms = Vec::new();
    for (rel, term) in found {
        let twice = std::iter::once(&term.term)
            .chain(&term.wrong)
            .any(|phrase| count[&phrase.key.join(" ")] > 1);
        if twice {
            let line = format!("{rel}: a word of this term is in the dictionary two times");
            refused.push((rel, line));
        } else {
            terms.push(term);
        }
    }
    terms
}

/// Reads one term. The line that is refused, or the file, is the message.
fn read_term(rel: &str, disk: &Path) -> Result<Term, String> {
    let text = read_file(rel, disk)?;
    dictionary::read_term(&text).map_err(|(line, reason)| match line {
        Some(n) => format!("{rel}:{n}: {reason}"),
        None => format!("{rel}: {reason}"),
    })
}

/// Reads one document. A file that is refused gives its message.
fn read_text(doc: &Document) -> Result<String, String> {
    read_file(&doc.path, &doc.disk)
}

/// Reads a file of at most 1 MiB, in UTF-8.
fn read_file(rel: &str, disk: &Path) -> Result<String, String> {
    let bytes =
        file_bytes(disk, MAX_LEN).map_err(|e| format!("{rel}: cannot read the file: {e}"))?;
    if bytes.len() > MAX_LEN {
        return Err(format!("{rel}: the file is larger than 1 MiB"));
    }
    String::from_utf8(bytes).map_err(|_| format!("{rel}: the file is not UTF-8"))
}
