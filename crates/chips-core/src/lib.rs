//! The core of chips.
//!
//! The core hashes, checks a signature, reads a requirement, and ties an item of evidence to a
//! build. It is small enough to read each line once. It prints nothing, reads no command line,
//! starts no AI and knows no plugin.
//!
//! Day 1 adds the hash, [`sha256_hex`]. Day 2 adds one line of a list of files, [`list_line`].
//! Day 3 adds the check of a signature, [`check_signature`], and the reading of its parts. Day 4
//! adds the reading of a requirement, [`read_requirement`], with its two steps, [`next_line`] and
//! [`header_line`]. Day 5 adds one line of an item of evidence, [`evidence_line`], and day 6 reads
//! one back, with [`evidence_value`]. Day 8 adds the comparison of a receipt with today,
//! [`agreement`]. Day 9 moves the opening of a file, [`open_regular`] and [`file_bytes`], here from
//! the crate `chips`, and adds the message for a refused document, [`refusal_message`]. Day 10
//! moves the reading of a receipt, [`read_receipt`], here from the crate `chips`. Day 11 moves
//! the walk of a folder, [`walk_tree`], and the lookup of one entry by its name, [`entry_named`],
//! here from the crate `chips-find`. Day 13 moves the reading of a signature, [`read_limited`], the
//! purpose `chips-receipt`, [`RECEIPT_PURPOSE`], and the words of a no, [`Reason::why`], here from
//! the crate `chips`. Day 18 adds the date, [`is_date`], and the reading of a waiver,
//! [`read_waiver`], with its purpose, [`WAIVER_PURPOSE`]. Day 19 adds the test that a date is past,
//! [`is_past`], and the reading of a debt, [`read_debt`]. Day 20 adds the reading of an approval,
//! [`read_approval`], with its purpose, [`APPROVAL_PURPOSE`], and the bytes of a list of files,
//! [`list_of`], which the hash of a list and the approvals both use.
//! `docs/plan.md` has the order.

mod agreement;
mod approval;
mod base64;
mod date;
mod debt;
mod evidence;
mod file;
mod receipt;
mod requirement;
mod signature;
mod signers;
mod ssh;
mod tree;
mod waiver;

pub use agreement::{Agreement, Points, agreement};
pub use approval::{APPROVAL_MAX, APPROVAL_PURPOSE, Approval, read_approval};
pub use date::{is_date, is_past};
pub use debt::{DEBT_MAX, Debt, read_debt};
pub use evidence::{evidence_line, evidence_value};
pub use file::{file_bytes, open_regular, read_limited};
pub use receipt::{
    Item, RECEIPT_LINE, RECEIPT_MAX, RECEIPT_PURPOSE, check_document, is_fingerprint, read_item,
    read_receipt,
};
pub use requirement::{
    HeaderLine, MAX_LEN, Refusal, Requirement, header_line, is_id, next_line, read_requirement,
    refusal_message, text_of,
};
pub use signature::{Check, Reason, Signature, check_signature, parse_signature};
pub use signers::{Signer, parse_signers};
pub use tree::{Tree, TreeFile, entry_named, walk_tree};
pub use waiver::{WAIVER_MAX, WAIVER_PURPOSE, Waiver, read_waiver};

use sha2::{Digest, Sha256};
use std::io::{self, Read};

/// Writes one line of a list of files at the start of `line`, and returns its length in bytes.
///
/// The line is the `fingerprint`, two spaces, the `name` and a `\n`. The fingerprint is taken as it
/// is. It returns `None` for a name that is empty or has a `\n`, a `\r` or a `\` in it, and also
/// when `line` is shorter than the line. The caller gives a `line` of at least
/// `fingerprint.len() + name.len() + 3` bytes.
pub fn list_line(fingerprint: &[u8], name: &[u8], line: &mut [u8]) -> Option<usize> {
    if name.is_empty() {
        return None;
    }
    let mut i = 0;
    while i < name.len() {
        if matches!(name[i], b'\n' | b'\r' | b'\\') {
            return None;
        }
        i += 1;
    }
    let len = fingerprint.len() + name.len() + 3;
    let line = line.get_mut(..len)?;
    let mut at = 0;
    i = 0;
    while i < fingerprint.len() {
        line[at] = fingerprint[i];
        at += 1;
        i += 1;
    }
    line[at] = b' ';
    line[at + 1] = b' ';
    at += 2;
    i = 0;
    while i < name.len() {
        line[at] = name[i];
        at += 1;
        i += 1;
    }
    line[at] = b'\n';
    Some(len)
}

/// The bytes of a list of files: one line of [`list_line`] for each file, in the order of `files`.
/// Each file is given as its fingerprint and its name. The caller gives the files in the order that
/// the list must have.
///
/// # Errors
///
/// `None` for a name that [`list_line`] refuses.
pub fn list_of(files: &[(&str, &str)]) -> Option<Vec<u8>> {
    let mut list = Vec::new();
    for (fingerprint, name) in files {
        let mut line = vec![0; fingerprint.len() + name.len() + 3];
        let n = list_line(fingerprint.as_bytes(), name.as_bytes(), &mut line)?;
        list.extend_from_slice(&line[..n]);
    }
    Some(list)
}

/// Reads every byte of `reader` and returns its SHA-256 fingerprint: 64 lowercase hex digits.
///
/// The bytes are taken as they are. Nothing is tidied, so a file with Windows line ends and the
/// same text with Unix line ends have different fingerprints.
///
/// # Errors
///
/// The first read error of `reader`. Then there is no fingerprint.
pub fn sha256_hex(reader: impl Read) -> io::Result<String> {
    Ok(hash_of::<Sha256>(reader)?
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// The SHA-256 of `bytes` that are in memory, as 64 lowercase hex digits. It is [`sha256_hex`] for
/// a slice, and a slice has no read error, so this gives the text and no error.
pub fn sha256_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The hash of everything that `reader` gives, read in parts, so that memory stays small.
pub(crate) fn hash_of<D: Digest>(mut reader: impl Read) -> io::Result<Vec<u8>> {
    let mut hasher = D::new();
    let mut buf = [0; 64 * 1024];
    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => hasher.update(&buf[..n]),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(hasher.finalize().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_million_a_takes_many_reads_and_keeps_the_published_answer() {
        let million = vec![b'a'; 1_000_000];
        assert_eq!(
            sha256_hex(&million[..]).unwrap(),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn a_fingerprint_of_bytes_in_memory_is_the_one_of_the_reader() {
        let text = b"receipt: 1\n";
        assert_eq!(sha256_of(text), sha256_hex(&text[..]).unwrap());
    }

    #[test]
    fn a_list_is_the_lines_of_its_files_in_the_order_given() {
        assert_eq!(
            list_of(&[("ab", "a b"), ("cd", "c")]).unwrap(),
            b"ab  a b\ncd  c\n"
        );
        assert_eq!(list_of(&[("ab", "a\\b")]), None);
    }

    #[test]
    fn a_line_is_fingerprint_two_spaces_name_and_line_end() {
        let mut line = [0; 12];
        assert_eq!(list_line(b"ab", b"a b", &mut line), Some(8));
        assert_eq!(&line[..8], b"ab  a b\n");
        assert_eq!(list_line(b"ab", b"", &mut line), None);
    }

    #[test]
    fn a_read_error_is_the_error_and_there_is_no_fingerprint() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("disk gone"))
            }
        }
        let err = sha256_hex(Broken).unwrap_err();
        assert_eq!(err.to_string(), "disk gone");
    }
}
