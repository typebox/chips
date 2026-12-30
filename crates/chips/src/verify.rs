//! The command `chips verify <file> <signature> <signers> <purpose>`: prints the name of a listed
//! signer who signed the file for the purpose, and ends with 1 when nobody did.

use crate::hash::open_regular;
use chips_core::{Check, Reason, check_signature, parse_signature, parse_signers};
use chips_plugin::{Exit, Plugin};
use std::ffi::{OsStr, OsString};
use std::fmt::Display;
use std::io::{self, Read, Write};
use std::path::Path;

/// A file of a signature or of a list of signers is read up to this many bytes.
const LIMIT: u64 = 1 << 20;

/// The plugin of `chips verify`.
pub struct Verify;

impl Plugin for Verify {
    fn name(&self) -> &'static str {
        "verify"
    }

    fn summary(&self) -> &'static str {
        "Check that a listed signer signed a file for a purpose"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(
                out,
                "Usage: chips verify <file> <signature> <signers> <purpose>\n\n{}",
                self.summary()
            )?;
            return Ok(Exit::Pass);
        }
        let [file, signature, signers, purpose] = args else {
            return usage(err);
        };
        if purpose.is_empty() {
            return usage(err);
        }
        // All three inputs are read before the answer, so an unreadable input has no answer.
        let signature_text = match read_limited(signature) {
            Ok(bytes) => bytes,
            Err(e) => return cannot_read(err, signature, e),
        };
        let signers_text = match read_limited(signers) {
            Ok(bytes) => bytes,
            Err(e) => return cannot_read(err, signers, e),
        };
        let signed = match open_regular(Path::new(file)) {
            Ok(opened) => opened,
            Err(e) => return cannot_read(err, file, e),
        };
        let Some(signature) = parse_signature(&signature_text) else {
            return cannot_read(
                err,
                signature,
                "not an SSH signature of the form chips reads",
            );
        };
        let Some(signers) = parse_signers(&signers_text) else {
            return cannot_read(
                err,
                signers,
                "not a list of signers of the form chips reads",
            );
        };
        match check_signature(&signature, &signers, purpose.as_encoded_bytes(), signed) {
            Ok(Check::Yes(name)) => {
                writeln!(out, "{name}")?;
                Ok(Exit::Pass)
            }
            Ok(Check::No(reason)) => {
                writeln!(err, "chips: {}", why(&reason))?;
                Ok(Exit::Fail)
            }
            Err(e) => cannot_read(err, file, e),
        }
    }
}

/// The bytes of the file at `path`, when it has at most 1 MiB.
pub(crate) fn read_limited(path: &OsStr) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    open_regular(Path::new(path))?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(io::Error::other("larger than 1 MiB"));
    }
    Ok(bytes)
}

/// Writes why `path` gives no answer, and ends with [`Exit::Error`].
fn cannot_read(err: &mut dyn Write, path: &OsStr, reason: impl Display) -> io::Result<Exit> {
    writeln!(err, "chips: cannot read {}: {reason}", path.display())?;
    Ok(Exit::Error)
}

/// The reason of a no, in words that say no more than chips knows.
pub(crate) fn why(reason: &Reason) -> &'static str {
    match reason {
        Reason::UnknownKey => "the key that made the signature is not in the list of signers",
        Reason::OtherPurpose => "the signature is for another purpose",
        Reason::BadSignature => "the signature is not good for these bytes",
    }
}

fn usage(err: &mut dyn Write) -> io::Result<Exit> {
    writeln!(
        err,
        "chips: usage: chips verify <file> <signature> <signers> <purpose>"
    )?;
    Ok(Exit::Usage)
}
