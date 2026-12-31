//! The command `chips words <folder>`: names each word that the dictionary in `docs/dictionary`
//! does not want. It looks in each requirement, each decision and each lens below `docs`.
//!
//! The answer is yes when no word is wrong, and no when some are. When a file is refused, there is
//! no answer, and the command names each refused file. `chips gate` never runs this command.

mod dictionary;
mod text;

use chips_core::{MAX_LEN, Refusal, entry_named, file_bytes, refusal_message, text_of, walk_tree};
use chips_plugin::{Exit, Plugin, report};
use dictionary::{Hit, Term, TrieBuilder};
use std::collections::{BTreeMap, HashMap};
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
                // Standard error has no buffer, so one line each is one write each.
                let mut buffered = io::BufWriter::new(err);
                for line in &found.lines {
                    writeln!(buffered, "{line}")?;
                }
                buffered.flush()?;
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
/// documents. Each refused path has one line, in the order of its bytes. Nothing is looked for
/// then.
fn check(folder: &Path) -> Result<Found, Vec<String>> {
    let documents = chips_find::documents(folder)?;
    // One line for each path. The first line put in is the one kept, so a document gives its own
    // reason before the dictionary can give another.
    let mut refused: BTreeMap<String, String> = BTreeMap::new();
    let mut texts = Vec::new();
    for doc in &documents {
        match read_file(&doc.path, &doc.disk) {
            Ok(text) => texts.push((doc.path.as_str(), text)),
            Err(line) => {
                refused.insert(doc.path.clone(), line);
            }
        }
    }
    let terms = read_terms(folder, &mut refused);
    if !refused.is_empty() {
        return Err(refused.into_values().collect());
    }

    let mut builder = TrieBuilder::new();
    for term in &terms {
        let hit = Hit {
            wrong: None,
            term: term.term.display.clone(),
        };
        builder.insert(&term.term.key, hit);
        for wrong in &term.wrong {
            let hit = Hit {
                wrong: Some(wrong.display.clone()),
                term: term.term.display.clone(),
            };
            builder.insert(&wrong.key, hit);
        }
    }
    let trie = builder.build();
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

/// The path of the dictionary, as it is written in a message.
const DICTIONARY: &str = "docs/dictionary";

/// Keeps the line of a refused path, unless the path has one already.
fn refuse(refused: &mut BTreeMap<String, String>, path: &str, line: String) {
    refused.entry(path.to_string()).or_insert(line);
}

/// Reads each term of `docs/dictionary`. The files that are refused go to `refused`, and so does
/// the folder itself when it has no term. A word that is in two terms, or in one term two times,
/// refuses each of those files.
fn read_terms(folder: &Path, refused: &mut BTreeMap<String, String>) -> Vec<Term> {
    let dict = match entry_named(&folder.join("docs"), "dictionary") {
        Ok(Some(path)) if path.is_dir() => path,
        Ok(_) => {
            let line = refusal_message(
                DICTIONARY,
                &Refusal::Document("there is no folder docs/dictionary"),
            );
            return refuse_dictionary(refused, line);
        }
        Err(e) => {
            let line = format!("{DICTIONARY}: cannot read the folder: {e}");
            return refuse_dictionary(refused, line);
        }
    };
    let tree = walk_tree(&dict, DICTIONARY);
    for (path, line) in tree.wrong {
        refuse(refused, &path, line);
    }
    let mut any = false;
    let mut found: Vec<(String, Term)> = Vec::new();
    for file in tree.files {
        let top = file
            .rel
            .strip_prefix("docs/dictionary/")
            .is_some_and(|n| !n.contains('/'));
        if !top || !file.name.ends_with(".md") {
            let reason = "is not a term, and a term is a .md file in docs/dictionary";
            refuse(
                refused,
                &file.rel,
                refusal_message(&file.rel, &Refusal::Document(reason)),
            );
            continue;
        }
        if file.name == "README.md" {
            continue;
        }
        any = true;
        match read_term(&file.rel, &file.disk) {
            Ok(term) => found.push((file.rel, term)),
            Err(line) => refuse(refused, &file.rel, line),
        }
    }
    if !any {
        let line = refusal_message(
            DICTIONARY,
            &Refusal::Document("there is no term in this folder"),
        );
        refuse(refused, DICTIONARY, line);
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
            let reason = "a word of this term is in the dictionary two times";
            refuse(
                refused,
                &rel,
                refusal_message(&rel, &Refusal::Document(reason)),
            );
        } else {
            terms.push(term);
        }
    }
    terms
}

/// Refuses the dictionary with `line`, and returns no term.
fn refuse_dictionary(refused: &mut BTreeMap<String, String>, line: String) -> Vec<Term> {
    refuse(refused, DICTIONARY, line);
    Vec::new()
}

/// Reads one term. The refusal of its file, or of its line, is the message.
fn read_term(rel: &str, disk: &Path) -> Result<Term, String> {
    let text = read_file(rel, disk)?;
    dictionary::read_term(&text).map_err(|refusal| refusal_message(rel, &refusal))
}

/// Reads a file of at most 1 MiB, in UTF-8. The message of a refused file is its line.
fn read_file(rel: &str, disk: &Path) -> Result<String, String> {
    let bytes =
        file_bytes(disk, MAX_LEN).map_err(|e| format!("{rel}: cannot read the file: {e}"))?;
    text_of(&bytes)
        .map(str::to_string)
        .map_err(|refusal| refusal_message(rel, &refusal))
}
