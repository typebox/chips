//! The list of signers: one public key on each line, with the name of the person who has it.

use crate::base64;
use crate::ssh::{ed25519_key, lines};

/// A person whose public key is in the list of signers.
pub struct Signer {
    name: String,
    key: [u8; 32],
}

impl Signer {
    /// The name of the person, as the list has it.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Reads a list of signers. A line with nothing in it, or with `#` as its first character, has no
/// meaning. Each other line is a name, `ssh-ed25519`, the key in base64, and then a comment or
/// nothing. The list has no value when a line has another form, or when one key is on two lines.
pub fn parse_signers(text: &[u8]) -> Option<Vec<Signer>> {
    std::str::from_utf8(text).ok()?;
    let mut signers: Vec<Signer> = Vec::new();
    for line in lines(text)? {
        let line = trim(line);
        if line.is_empty() || line[0] == b'#' {
            continue;
        }
        let (name, rest) = word(line);
        let (kind, rest) = word(rest);
        let (encoded, _comment) = word(rest);
        if !valid_name(name) || kind != b"ssh-ed25519" {
            return None;
        }
        let key = ed25519_key(&base64::decode(encoded)?)?;
        if signers.iter().any(|s| s.key == key) {
            return None;
        }
        signers.push(Signer {
            name: String::from_utf8(name.to_vec()).ok()?,
            key,
        });
    }
    Some(signers)
}

/// The key of a signer, for the check of a signature.
pub(crate) fn key_of(signer: &Signer) -> &[u8; 32] {
    &signer.key
}

/// A name has only letters, digits, and the characters `.`, `_`, `-`, `+` and `@`.
fn valid_name(name: &[u8]) -> bool {
    !name.is_empty()
        && name
            .iter()
            .all(|&b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'+' | b'@'))
}

fn is_space(b: u8) -> bool {
    b == b' ' || b == b'\t'
}

/// The line without its spaces and tabs at both ends.
fn trim(line: &[u8]) -> &[u8] {
    let start = line
        .iter()
        .position(|&b| !is_space(b))
        .unwrap_or(line.len());
    let end = line
        .iter()
        .rposition(|&b| !is_space(b))
        .map_or(start, |i| i + 1);
    &line[start..end]
}

/// The first word of `line`, and what comes after it. The word ends at a space or a tab.
fn word(line: &[u8]) -> (&[u8], &[u8]) {
    let start = line
        .iter()
        .position(|&b| !is_space(b))
        .unwrap_or(line.len());
    let line = &line[start..];
    let end = line.iter().position(|&b| is_space(b)).unwrap_or(line.len());
    line.split_at(end)
}
