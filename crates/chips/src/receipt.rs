//! The command `chips receipt <requirement> <build> <evidence>`: when the requirement, the build and
//! the evidence agree, prints a receipt. The receipt is the evidence with one line before it.

use crate::hash::open_regular;
use crate::read::{file_bytes, refusal_message};
use chips_core::{MAX_LEN, Refusal, evidence_value, is_id, read_requirement, sha256_hex};
use chips_plugin::{Exit, Plugin};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips receipt <requirement> <build> <evidence>";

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
        let requirement_text = match file_bytes(requirement_path) {
            Ok(text) => text,
            Err(e) => {
                writeln!(err, "{}: {e}", requirement_path.display())?;
                return Ok(Exit::Error);
            }
        };
        let req = match read_requirement(&requirement_text) {
            Ok(req) => req,
            Err(refusal) => {
                writeln!(err, "{}", refusal_message(requirement_path, &refusal))?;
                return Ok(Exit::Error);
            }
        };
        let evidence_path = Path::new(evidence);
        let evidence_text = match file_bytes(evidence_path) {
            Ok(text) => text,
            Err(e) => {
                writeln!(err, "{}: {e}", evidence_path.display())?;
                return Ok(Exit::Error);
            }
        };
        let item = match read_item(&evidence_text) {
            Ok(item) => item,
            Err(refusal) => {
                writeln!(err, "{}", refusal_message(evidence_path, &refusal))?;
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
        out.write_all(b"receipt: 1\n")?;
        out.write_all(&evidence_text)?;
        Ok(Exit::Pass)
    }
}

/// The values of an item of evidence that a receipt compares, as the bytes of the file.
struct Item<'a> {
    id: &'a [u8],
    requirement_sha256: &'a [u8],
    build_sha256: &'a [u8],
    verdict: &'a [u8],
}

/// Reads the six lines of an item of evidence, in the order that `chips evidence` writes them, and
/// nothing after the sixth line.
fn read_item(text: &[u8]) -> Result<Item<'_>, Refusal> {
    if text.len() > MAX_LEN {
        return Err(Refusal::Document("the file is larger than 1 MiB"));
    }
    if std::str::from_utf8(text).is_err() {
        return Err(Refusal::Document("the file is not UTF-8"));
    }
    let (id, rest) = line(
        text,
        1,
        "requirement",
        is_id,
        "the id is not the form of an id",
    )?;
    let (requirement_sha256, rest) = line(
        rest,
        2,
        "requirement-sha256",
        is_fingerprint,
        "the fingerprint is not 64 characters from 0 to 9 and a to f",
    )?;
    let (build_sha256, rest) = line(
        rest,
        3,
        "build-sha256",
        is_fingerprint,
        "the fingerprint is not 64 characters from 0 to 9 and a to f",
    )?;
    let (verdict, rest) = line(
        rest,
        4,
        "verdict",
        is_verdict,
        "the verdict is not pass or fail",
    )?;
    let (_, rest) = line(rest, 5, "tool", any, "")?;
    let (_, rest) = line(rest, 6, "tool-version", any, "")?;
    if !rest.is_empty() {
        return Err(Refusal::Line {
            line: 7,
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

/// Accepts every value. The value of a tool is already checked when `evidence_value` reads it.
fn any(_: &[u8]) -> bool {
    true
}
