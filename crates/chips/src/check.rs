//! The command `chips check <requirement> <build> <receipt> <signature> <signers>`: says whether a
//! receipt is current. It is current when its requirement, its build and its signature agree with
//! the files of today. Yes prints the receipt, and no ends with 1.

use crate::hash::open_regular;
use crate::read::{file_bytes, refusal_message};
use crate::receipt::check_document;
use crate::verify::{read_limited, why};
use crate::verify_receipt::{PURPOSE, RECEIPT_MAX, check_lines};
use chips_core::{
    Check, MAX_LEN, Points, agreement, check_signature, parse_signature, parse_signers,
    read_requirement, sha256_hex,
};
use chips_plugin::{Exit, Plugin};
use std::ffi::OsString;
use std::fmt::Display;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips check <requirement> <build> <receipt> <signature> <signers>";

/// The plugin of `chips check`.
pub struct CheckCommand;

impl Plugin for CheckCommand {
    fn name(&self) -> &'static str {
        "check"
    }

    fn summary(&self) -> &'static str {
        "Say whether a receipt is current: its requirement, its build and its signature agree"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [requirement, build, receipt, signature, signers] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        // Each file is opened and read one time, before any answer. A file that cannot be read has
        // no answer, so the first one that fails ends the command.
        let requirement_path = Path::new(requirement);
        let requirement_text = match file_bytes(requirement_path, MAX_LEN) {
            Ok(text) => text,
            Err(e) => return no_answer(err, requirement_path, e),
        };
        let build_path = Path::new(build);
        let build_hash = match open_regular(build_path).and_then(sha256_hex) {
            Ok(hash) => hash,
            Err(e) => return no_answer(err, build_path, e),
        };
        let receipt_path = Path::new(receipt);
        let receipt_bytes = match file_bytes(receipt_path, RECEIPT_MAX) {
            Ok(bytes) => bytes,
            Err(e) => return no_answer(err, receipt_path, e),
        };
        let signature_path = Path::new(signature);
        let signature_text = match read_limited(signature_path.as_os_str()) {
            Ok(bytes) => bytes,
            Err(e) => return no_answer(err, signature_path, e),
        };
        let signers_path = Path::new(signers);
        let signers_text = match read_limited(signers_path.as_os_str()) {
            Ok(bytes) => bytes,
            Err(e) => return no_answer(err, signers_path, e),
        };
        // Every file with a wrong form is named on standard error. Then there is no answer, so a
        // no is not given.
        let req = read_requirement(&requirement_text);
        let item =
            check_document(&receipt_bytes, RECEIPT_MAX).and_then(|()| check_lines(&receipt_bytes));
        let sig = parse_signature(&signature_text);
        let list = parse_signers(&signers_text);
        if let Err(refusal) = &req {
            writeln!(err, "{}", refusal_message(requirement_path, refusal))?;
        }
        if let Err(refusal) = &item {
            writeln!(err, "{}", refusal_message(receipt_path, refusal))?;
        }
        if sig.is_none() {
            writeln!(
                err,
                "{}: not an SSH signature of the form chips reads",
                signature_path.display()
            )?;
        }
        if list.is_none() {
            writeln!(
                err,
                "{}: not a list of signers of the form chips reads",
                signers_path.display()
            )?;
        }
        let (Ok(req), Ok(item), Some(sig), Some(list)) = (req, item, sig, list) else {
            return Ok(Exit::Error);
        };
        // The three points are compared with the bytes read above. The signature is checked on the
        // same receipt bytes that the points came from.
        let requirement_sha256 = sha256_hex(&requirement_text[..])?;
        let today = Points {
            id: req.id,
            requirement_sha256: requirement_sha256.as_bytes(),
            build_sha256: build_hash.as_bytes(),
        };
        let receipt_points = Points {
            id: item.id,
            requirement_sha256: item.requirement_sha256,
            build_sha256: item.build_sha256,
        };
        let check = check_signature(&sig, &list, PURPOSE, &receipt_bytes[..])?;
        let agreed = agreement(&receipt_points, &today, matches!(check, Check::Yes(_)));
        // Each point that does not agree has its word, and a point that agrees has none.
        if !agreed.requirement {
            writeln!(
                err,
                "requirement: this is not the requirement of the receipt"
            )?;
        }
        if !agreed.build {
            writeln!(err, "build: this is not the build of the receipt")?;
        }
        if let Check::No(reason) = &check {
            writeln!(err, "signature: {}", why(reason))?;
        }
        if let (true, Check::Yes(name)) = (agreed.is_current(), &check) {
            writeln!(out, "signer: {name}")?;
            out.write_all(&receipt_bytes)?;
            return Ok(Exit::Pass);
        }
        Ok(Exit::Fail)
    }
}

/// Writes why `path` gives no answer, and ends with [`Exit::Error`].
fn no_answer(err: &mut dyn Write, path: &Path, reason: impl Display) -> io::Result<Exit> {
    writeln!(err, "{}: {reason}", path.display())?;
    Ok(Exit::Error)
}
