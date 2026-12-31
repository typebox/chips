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

/// The answer of [`check_signature`].
#[derive(Debug, PartialEq, Eq)]
pub enum Check<'a> {
    /// A signer in the list signed the bytes for the purpose. The name is the one in the list.
    Yes(&'a str),
    /// No signer in the list signed them. The reason is the first one that is true.
    No(Reason),
}

/// Why the answer of [`check_signature`] is no.
#[derive(Debug, PartialEq, Eq)]
pub enum Reason {
    /// The key that made the signature is not in the list of signers.
    UnknownKey,
    /// The signature is for another purpose.
    OtherPurpose,
    /// The signature is not good for these bytes. chips cannot tell changed bytes from a forged
    /// signature, so both give this reason.
    BadSignature,
}

impl Reason {
    /// The reason in words that say no more than chips knows.
    pub fn why(&self) -> &'static str {
        match self {
            Reason::UnknownKey => "the key that made the signature is not in the list of signers",
            Reason::OtherPurpose => "the signature is for another purpose",
            Reason::BadSignature => "the signature is not good for these bytes",
        }
    }
}

/// Checks that a signer in `signers` signed the bytes of `file` for `purpose`. The file is read to
/// its end, in parts, so a large file needs little memory.
///
/// # Errors
///
/// The first read error of `file`. Then there is no answer.
pub fn check_signature<'a>(
    signature: &Signature,
    signers: &'a [Signer],
    purpose: &[u8],
    file: impl Read,
) -> io::Result<Check<'a>> {
    let digest = match signature.hash {
        Hash::Sha256 => hash_of::<Sha256>(file)?,
        Hash::Sha512 => hash_of::<Sha512>(file)?,
    };
    let Some(signer) = signers.iter().find(|s| key_of(s) == &signature.key) else {
        return Ok(Check::No(Reason::UnknownKey));
    };
    if signature.purpose.as_slice() != purpose {
        return Ok(Check::No(Reason::OtherPurpose));
    }
    let mut signed = MAGIC.to_vec();
    push_text(&mut signed, &signature.purpose);
    push_text(&mut signed, b"");
    push_text(&mut signed, signature.hash.name());
    push_text(&mut signed, &digest);
    let Ok(key) = VerifyingKey::from_bytes(key_of(signer)) else {
        return Ok(Check::No(Reason::BadSignature));
    };
    let sig = ed25519_dalek::Signature::from_bytes(&signature.signature);
    if key.verify_strict(&signed, &sig).is_ok() {
        Ok(Check::Yes(signer.name()))
    } else {
        Ok(Check::No(Reason::BadSignature))
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_signers;

    // The case `another-signer`: `ben` signed `NOTE` for `release`.
    const SIG: &[u8] = b"-----BEGIN SSH SIGNATURE-----
U1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgpul6KeX4fJ++tmtecesenNz1WG
0kYQdVpwjMv+gQmt8AAAAHcmVsZWFzZQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy
NTUxOQAAAEDA0V50g172KHkUFJpRMBSRN6Y1OzjOLzFRRomTrzXG6FIDJqqLGJ1AGv37OV
IZibhpH2hRR2jEcNU7zsJzMF4G
-----END SSH SIGNATURE-----
";
    const SIGNERS: &[u8] = b"ana ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIEpeMJGK9sAjTSzJU2pY6Dp0TfHZvS5RLJ2ppK2QTAtN laptop
ben@example.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKbpeinl+HyfvrZrXnHrHpzc9VhtJGEHVacIzL/oEJrf
";
    const NOTE: &[u8] = b"version 1.0 is ready\n";

    #[test]
    fn a_no_says_which_of_the_three_reasons_it_is() {
        let sig = parse_signature(SIG).unwrap();
        let signers = parse_signers(SIGNERS).unwrap();
        assert_eq!(
            answer(&sig, &signers, b"release", NOTE),
            Check::Yes("ben@example.com")
        );
        assert_eq!(
            answer(&sig, &[], b"release", NOTE),
            Check::No(Reason::UnknownKey)
        );
        assert_eq!(
            answer(&sig, &signers, b"backup", NOTE),
            Check::No(Reason::OtherPurpose)
        );
        assert_eq!(
            answer(&sig, &signers, b"release", b"version 2.0 is ready\n"),
            Check::No(Reason::BadSignature)
        );
    }

    /// The answer for these bytes. Each test case is one call of it.
    fn answer<'a>(
        sig: &Signature,
        signers: &'a [Signer],
        purpose: &[u8],
        file: &[u8],
    ) -> Check<'a> {
        check_signature(sig, signers, purpose, file).unwrap()
    }
}
