//! The command `chips verify-receipt <receipt> <signature> <signers>`: prints the name of a listed
//! signer who signed the receipt for the purpose `chips-receipt`, and then the receipt. It ends with
//! 1 when nobody did, and with 3 when the receipt is not a receipt that `chips receipt` can print.

use crate::read::{file_bytes, refusal_message};
use crate::receipt::{Item, RECEIPT_LINE, check_document, read_item};
use crate::verify::{read_limited, why};
use chips_core::{Check, MAX_LEN, Refusal, check_signature, parse_signature, parse_signers};
use chips_plugin::{Exit, Plugin};
use std::ffi::OsString;
use std::fmt::Display;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips verify-receipt <receipt> <signature> <signers>";

/// The purpose of a signed receipt, in these exact letters.
pub(crate) const PURPOSE: &[u8] = b"chips-receipt";

/// The largest receipt: the largest evidence, with the line `receipt: 1` before it.
pub(crate) const RECEIPT_MAX: usize = MAX_LEN + RECEIPT_LINE.len();

/// The plugin of `chips verify-receipt`.
pub struct VerifyReceipt;

impl Plugin for VerifyReceipt {
    fn name(&self) -> &'static str {
        "verify-receipt"
    }

    fn summary(&self) -> &'static str {
        "Check that a listed signer signed a receipt"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [receipt, signature, signers] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        // The receipt is read one time, and the check and the output use these same bytes. All three
        // files are read before the answer, so a file that is wrong has no answer.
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
        // Every file with a wrong form is named on standard error, the receipt first. Then there is no
        // answer, so a no is not given.
        let receipt_check =
            check_document(&receipt_bytes, RECEIPT_MAX).and_then(|()| check_lines(&receipt_bytes));
        let sig = parse_signature(&signature_text);
        let list = parse_signers(&signers_text);
        if let Err(refusal) = &receipt_check {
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
        let (Some(sig), Some(list), Ok(_)) = (sig, list, receipt_check) else {
            return Ok(Exit::Error);
        };
        match check_signature(&sig, &list, PURPOSE, &receipt_bytes[..]) {
            Ok(Check::Yes(name)) => {
                writeln!(out, "signer: {name}")?;
                out.write_all(&receipt_bytes)?;
                Ok(Exit::Pass)
            }
            Ok(Check::No(reason)) => {
                writeln!(err, "chips: {}", why(&reason))?;
                Ok(Exit::Fail)
            }
            Err(e) => no_answer(err, receipt_path, e),
        }
    }
}

/// Reads the lines of a receipt: `receipt: 1`, then the six lines of evidence with the verdict
/// `pass`, and nothing after the sixth line. The line numbers start at 1. It returns the values of
/// the six lines.
pub(crate) fn check_lines(text: &[u8]) -> Result<Item<'_>, Refusal> {
    let Some(evidence) = text.strip_prefix(RECEIPT_LINE) else {
        return Err(Refusal::Line {
            line: 1,
            reason: "the first line is not receipt: 1",
        });
    };
    read_item(evidence, 2, true)
}

/// Writes why `path` gives no answer, and ends with [`Exit::Error`].
fn no_answer(err: &mut dyn Write, path: &Path, reason: impl Display) -> io::Result<Exit> {
    writeln!(err, "{}: {reason}", path.display())?;
    Ok(Exit::Error)
}
