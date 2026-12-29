//! An SSH signature of a file, in the form that `ssh-keygen -Y sign` writes.
//!
//! The person signs these bytes: `SSHSIG`, the purpose, an empty text, the name of the hash, and
//! the hash of the file. The check reads the file once, and keeps only its hash.

use crate::base64;
use crate::hash_of;
use crate::signers::{Signer, key_of};
use crate::ssh::{self, Reader};
use ed25519_dalek::VerifyingKey;
use sha2::{Sha256, Sha512};
use std::io::{self, Read};

const BEGIN: &[u8] = b"-----BEGIN SSH SIGNATURE-----";
const END: &[u8] = b"-----END SSH SIGNATURE-----";
const MAGIC: &[u8] = b"SSHSIG";

/// The hash of the file. Only these two names are allowed.
#[derive(Clone, Copy)]
enum Hash {
    Sha256,
    Sha512,
}

impl Hash {
    /// The name of the hash in the signature.
    fn name(self) -> &'static [u8] {
        match self {
            Hash::Sha256 => b"sha256",
            Hash::Sha512 => b"sha512",
        }
    }
}

/// One SSH signature, read from a signature file.
pub struct Signature {
    key: [u8; 32],
    purpose: Vec<u8>,
    hash: Hash,
    signature: [u8; 64],
}

/// Reads a signature file. It has one line of `BEGIN`, one or more lines of base64, and one line of
/// `END`. Any other form has no value, and so has a signature with bytes that are not in its form.
pub fn parse_signature(text: &[u8]) -> Option<Signature> {
    let blob = unarmor(text)?;
    let mut r = Reader::new(&blob);
    if r.take(MAGIC.len())? != MAGIC || r.take(4)? != b"\0\0\0\x01" {
        return None;
    }
    let key = ssh::ed25519_key(r.text()?)?;
    let purpose = r.text()?.to_vec();
    if !r.text()?.is_empty() {
        return None;
    }
    let hash = match r.text()? {
        b"sha256" => Hash::Sha256,
        b"sha512" => Hash::Sha512,
        _ => return None,
    };
    let signature = ssh::ed25519_signature(r.text()?)?;
    if !r.is_empty() {
        return None;
    }
    Some(Signature {
        key,
        purpose,
        hash,
        signature,
    })
}

/// Checks that a signer in `signers` signed the bytes of `file` for `purpose`. It returns the
/// signer's name when the answer is yes, and nothing when it is no. The file is read to its end,
/// in parts, so a large file needs little memory.
///
/// # Errors
///
/// The first read error of `file`. Then there is no answer.
pub fn check_signature<'a>(
    signature: &Signature,
    signers: &'a [Signer],
    purpose: &[u8],
    file: impl Read,
) -> io::Result<Option<&'a str>> {
    let digest = match signature.hash {
        Hash::Sha256 => hash_of::<Sha256>(file)?,
        Hash::Sha512 => hash_of::<Sha512>(file)?,
    };
    let Some(signer) = signers.iter().find(|s| key_of(s) == &signature.key) else {
        return Ok(None);
    };
    if signature.purpose.as_slice() != purpose {
        return Ok(None);
    }
    let mut signed = MAGIC.to_vec();
    push_text(&mut signed, &signature.purpose);
    push_text(&mut signed, b"");
    push_text(&mut signed, signature.hash.name());
    push_text(&mut signed, &digest);
    let Ok(key) = VerifyingKey::from_bytes(key_of(signer)) else {
        return Ok(None);
    };
    let sig = ed25519_dalek::Signature::from_bytes(&signature.signature);
    let good = key.verify_strict(&signed, &sig).is_ok();
    Ok(good.then_some(signer.name()))
}

/// The bytes of a signature file between its `BEGIN` and `END` lines, undone from base64.
fn unarmor(text: &[u8]) -> Option<Vec<u8>> {
    let lines = ssh::lines(text)?;
    let (first, rest) = lines.split_first()?;
    let (last, body) = rest.split_last()?;
    if *first != BEGIN || *last != END || body.is_empty() || body.iter().any(|l| l.is_empty()) {
        return None;
    }
    base64::decode(&body.concat())
}

/// Adds `text` to `out` as an SSH text: its length in four bytes, and then the bytes.
fn push_text(out: &mut Vec<u8>, text: &[u8]) {
    out.extend_from_slice(&(text.len() as u32).to_be_bytes());
    out.extend_from_slice(text);
}
