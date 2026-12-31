//! The command `chips receipt <requirement> <build> <evidence>`: when the requirement, the build and
//! the evidence agree, prints a receipt. The receipt is the evidence with one line before it.

use chips_core::{
    MAX_LEN, RECEIPT_LINE, check_document, file_bytes, open_regular, read_item, read_requirement,
    refusal_message, sha256_hex,
};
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
