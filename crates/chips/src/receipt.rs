//! The command `chips receipt <requirement> <build> <evidence>`: when the requirement, the build and
//! the evidence agree, prints a receipt. The receipt is the evidence with one line before it.

use chips_core::{
    MAX_LEN, Refusal, evidence_value, file_bytes, is_id, open_regular, read_requirement,
    refusal_message, sha256_hex,
};
use chips_plugin::{Exit, Plugin};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips receipt <requirement> <build> <evidence>";

/// The first line of a receipt. It is 11 bytes, so a receipt can be 11 bytes larger than the
/// evidence in it.
pub(crate) const RECEIPT_LINE: &[u8] = b"receipt: 1\n";

/// The plugin of `chips receipt`.
pub struct Receipt;

impl Plugin for Receipt {
    fn name(&self) -> &'static str {
        "receipt"
    }

    fn summary(&self) -> &'static str {
        "Print a receipt when a requirement, a build and an item of evidence agree"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [requirement, build, evidence] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        // All three files are read and checked before the answer. A file that is wrong has no answer.
        let requirement_path = Path::new(requirement);
        let requirement_text = match file_bytes(requirement_path, MAX_LEN) {
            Ok(text) => text,
            Err(e) => {
                writeln!(err, "{}: {e}", requirement_path.display())?;
                return Ok(Exit::Error);
            }
        };
        let req = match read_requirement(&requirement_text) {
            Ok(req) => req,
            Err(refusal) => {
                writeln!(
                    err,
                    "{}",
                    refusal_message(requirement_path.display(), &refusal)
                )?;
                return Ok(Exit::Error);
            }
        };
        let evidence_path = Path::new(evidence);
        let evidence_text = match file_bytes(evidence_path, MAX_LEN) {
            Ok(text) => text,
            Err(e) => {
                writeln!(err, "{}: {e}", evidence_path.display())?;
                return Ok(Exit::Error);
            }
        };
        let item = match check_document(&evidence_text, MAX_LEN)
            .and_then(|()| read_item(&evidence_text, 1, false))
        {
            Ok(item) => item,
            Err(refusal) => {
                writeln!(
                    err,
                    "{}",
                    refusal_message(evidence_path.display(), &refusal)
                )?;
                return Ok(Exit::Error);
            }
        };
        let build_path = Path::new(build);
        let build_hash = match open_regular(build_path).and_then(sha256_hex) {
            Ok(hash) => hash,
            Err(e) => {
                writeln!(err, "{}: {e}", build_path.display())?;
                return Ok(Exit::Error);
            }
        };
        let requirement_hash = sha256_hex(&requirement_text[..])?;
        // Each point that is false has its word on standard error. A point that agrees has none.
        let mut no = false;
        if item.id != req.id || item.requirement_sha256 != requirement_hash.as_bytes() {
            writeln!(err, "requirement: the evidence is for another requirement")?;
            no = true;
        }
        if item.build_sha256 != build_hash.as_bytes() {
            writeln!(err, "build: the evidence is for another build")?;
            no = true;
        }
        if item.verdict != b"pass" {
            writeln!(err, "verdict: the verdict is not pass")?;
            no = true;
        }
        if no {
            return Ok(Exit::Fail);
        }
        out.write_all(RECEIPT_LINE)?;
        out.write_all(&evidence_text)?;
        Ok(Exit::Pass)
    }
}

/// Checks the file as a whole: it has at most `max` bytes, and it is UTF-8. A file that fails this
/// has no line number in its message, so this comes before the lines.
pub(crate) fn check_document(text: &[u8], max: usize) -> Result<(), Refusal> {
    if text.len() > max {
        return Err(Refusal::Document("the file is too large"));
    }
    if std::str::from_utf8(text).is_err() {
        return Err(Refusal::Document("the file is not UTF-8"));
    }
    Ok(())
}

/// The values of an item of evidence that a receipt compares, as the bytes of the file.
pub(crate) struct Item<'a> {
    pub(crate) id: &'a [u8],
    pub(crate) requirement_sha256: &'a [u8],
    pub(crate) build_sha256: &'a [u8],
    pub(crate) verdict: &'a [u8],
}

/// Reads the six lines of an item of evidence, in the order that `chips evidence` writes them, and
/// nothing after the sixth line. The first of the six lines has the number `first`. With
/// `pass_only`, the verdict must be `pass`, and `fail` is a wrong line.
pub(crate) fn read_item(text: &[u8], first: usize, pass_only: bool) -> Result<Item<'_>, Refusal> {
    let (verdict_ok, verdict_reason): (fn(&[u8]) -> bool, &'static str) = if pass_only {
        (is_pass, "the verdict is not pass")
    } else {
        (is_verdict, "the verdict is not pass or fail")
    };
    let (id, rest) = line(
        text,
        first,
        "requirement",
        is_id,
        "the id is not the form of an id",
    )?;
    let (requirement_sha256, rest) = line(
        rest,
        first + 1,
        "requirement-sha256",
        is_fingerprint,
        "the fingerprint is not 64 characters from 0 to 9 and a to f",
    )?;
    let (build_sha256, rest) = line(
        rest,
        first + 2,
        "build-sha256",
        is_fingerprint,
        "the fingerprint is not 64 characters from 0 to 9 and a to f",
    )?;
    let (verdict, rest) = line(rest, first + 3, "verdict", verdict_ok, verdict_reason)?;
    let (_, rest) = line(rest, first + 4, "tool", any, "")?;
    let (_, rest) = line(rest, first + 5, "tool-version", any, "")?;
    if !rest.is_empty() {
        return Err(Refusal::Line {
            line: first + 6,
            reason: "there is a line after the sixth line",
        });
    }
    Ok(Item {
        id,
        requirement_sha256,
        build_sha256,
        verdict,
    })
}

/// Reads line `number` of `text`, which must be `name` with a value that `accepts` takes. It
/// returns the value, and the text after the line.
fn line<'a>(
    text: &'a [u8],
    number: usize,
    name: &str,
    accepts: fn(&[u8]) -> bool,
    reason: &'static str,
) -> Result<(&'a [u8], &'a [u8]), Refusal> {
    let Some((value, rest)) = evidence_value(name.as_bytes(), text) else {
        return Err(Refusal::Line {
            line: number,
            reason: "the line is missing, or it has another name or another value",
        });
    };
    if !accepts(value) {
        return Err(Refusal::Line {
            line: number,
            reason,
        });
    }
    Ok((value, rest))
}

/// Whether `text` is a fingerprint: 64 characters from `0` to `9` and `a` to `f`.
fn is_fingerprint(text: &[u8]) -> bool {
    text.len() == 64 && text.iter().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `text` is a verdict that `chips evidence` writes: `pass` or `fail`.
fn is_verdict(text: &[u8]) -> bool {
    text == b"pass" || text == b"fail"
}

/// Whether `text` is the verdict `pass`, the only one that a receipt has.
fn is_pass(text: &[u8]) -> bool {
    text == b"pass"
}

/// Accepts every value. The value of a tool is already checked when `evidence_value` reads it.
fn any(_: &[u8]) -> bool {
    true
}
