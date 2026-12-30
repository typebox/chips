//! The command `chips verify-receipt <receipt> <signature> <signers>`: prints the name of a listed
//! signer who signed the receipt for the purpose `chips-receipt`, and then the receipt. It ends with
//! 1 when nobody did, and with 3 when the receipt is not a receipt that `chips receipt` can print.

use crate::read::{file_bytes, refusal_message};
use crate::receipt::{Item, RECEIPT_LINE, check_document, read_item};
use crate::verify::{read_limited, why};
use chips_core::{
    Check, MAX_LEN, Refusal, Signature, Signer, check_signature, parse_signature, parse_signers,
};
use chips_plugin::{Exit, Plugin};
use std::ffi::{OsStr, OsString};
use std::fmt::Display;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips verify-receipt <receipt> <signature> <signers>";

/// The purpose of a signed receipt, in these exact letters.
const PURPOSE: &[u8] = b"chips-receipt";

/// The largest receipt: the largest evidence, with the line `receipt: 1` before it.
const RECEIPT_MAX: usize = MAX_LEN + RECEIPT_LINE.len();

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
        let Some(files) = SignedFiles::read(receipt, signature, signers, err)? else {
            return Ok(Exit::Error);
        };
        let Some(signed) = files.parse(err)? else {
            return Ok(Exit::Error);
        };
        match signed.check()? {
            Check::Yes(name) => files.print(name, out),
            Check::No(reason) => {
                writeln!(err, "chips: {}", why(&reason))?;
                Ok(Exit::Fail)
            }
        }
    }
}

/// A receipt, its signature and the list of signers, as the bytes of the three files. Each file is
/// read one time, so the check and the output use the same bytes.
pub(crate) struct SignedFiles<'a> {
    receipt: (&'a Path, Vec<u8>),
    signature: (&'a Path, Vec<u8>),
    signers: (&'a Path, Vec<u8>),
}

/// What the three files say, when each one has a good form.
pub(crate) struct Signed<'a> {
    /// The values of the receipt.
    pub(crate) item: Item<'a>,
    receipt: &'a [u8],
    signature: Signature,
    signers: Vec<Signer>,
}

impl<'a> SignedFiles<'a> {
    /// Reads the three files. `None` means that chips cannot read one of them, and `err` says which.
    pub(crate) fn read(
        receipt: &'a OsStr,
        signature: &'a OsStr,
        signers: &'a OsStr,
        err: &mut dyn Write,
    ) -> io::Result<Option<Self>> {
        let [receipt, signature, signers] = [receipt, signature, signers].map(Path::new);
        let receipt_bytes = match file_bytes(receipt, RECEIPT_MAX) {
            Ok(bytes) => bytes,
            Err(e) => return no_answer(err, receipt, e).map(|_| None),
        };
        let signature_text = match read_limited(signature.as_os_str()) {
            Ok(bytes) => bytes,
            Err(e) => return no_answer(err, signature, e).map(|_| None),
        };
        let signers_text = match read_limited(signers.as_os_str()) {
            Ok(bytes) => bytes,
            Err(e) => return no_answer(err, signers, e).map(|_| None),
        };
        Ok(Some(SignedFiles {
            receipt: (receipt, receipt_bytes),
            signature: (signature, signature_text),
            signers: (signers, signers_text),
        }))
    }

    /// Reads the forms of the three files. `None` means that a form is wrong. Then `err` names every
    /// file with a wrong form, the receipt first.
    pub(crate) fn parse(&self, err: &mut dyn Write) -> io::Result<Option<Signed<'_>>> {
        let (receipt_path, receipt) = &self.receipt;
        let item = check_document(receipt, RECEIPT_MAX).and_then(|()| check_lines(receipt));
        let signature = parse_signature(&self.signature.1);
        let signers = parse_signers(&self.signers.1);
        if let Err(refusal) = &item {
            writeln!(err, "{}", refusal_message(receipt_path, refusal))?;
        }
        if signature.is_none() {
            let reason = "not an SSH signature of the form chips reads";
            no_answer(err, self.signature.0, reason)?;
        }
        if signers.is_none() {
            let reason = "not a list of signers of the form chips reads";
            no_answer(err, self.signers.0, reason)?;
        }
        let (Ok(item), Some(signature), Some(signers)) = (item, signature, signers) else {
            return Ok(None);
        };
        Ok(Some(Signed {
            item,
            receipt,
            signature,
            signers,
        }))
    }

    /// Prints a yes: the name of the signer, and then each byte of the receipt.
    pub(crate) fn print(&self, name: &str, out: &mut dyn Write) -> io::Result<Exit> {
        writeln!(out, "signer: {name}")?;
        out.write_all(&self.receipt.1)?;
        Ok(Exit::Pass)
    }
}

impl Signed<'_> {
    /// Whether a listed person signed exactly this receipt, for the purpose `chips-receipt`.
    pub(crate) fn check(&self) -> io::Result<Check<'_>> {
        check_signature(&self.signature, &self.signers, PURPOSE, self.receipt)
    }
}

/// Reads the lines of a receipt: `receipt: 1`, then the six lines of evidence with the verdict
/// `pass`, and nothing after the sixth line. The line numbers start at 1. It returns the values of
/// the six lines.
fn check_lines(text: &[u8]) -> Result<Item<'_>, Refusal> {
    let Some(evidence) = text.strip_prefix(RECEIPT_LINE) else {
        return Err(Refusal::Line {
            line: 1,
            reason: "the first line is not receipt: 1",
        });
    };
    read_item(evidence, 2, true)
}

/// Writes why `path` gives no answer, and ends with [`Exit::Error`].
pub(crate) fn no_answer(
    err: &mut dyn Write,
    path: &Path,
    reason: impl Display,
) -> io::Result<Exit> {
    writeln!(err, "{}: {reason}", path.display())?;
    Ok(Exit::Error)
}
