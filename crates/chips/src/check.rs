//! The command `chips check <requirement> <build> <receipt> <signature> <signers>`: says whether a
//! receipt is current. It is current when its requirement, its build and its signature agree with
//! the files of today. Yes prints the receipt, and no ends with 1.

use crate::verify::why;
use crate::verify_receipt::{SignedFiles, no_answer};
use chips_core::{
    Check, MAX_LEN, Points, agreement, file_bytes, open_regular, read_requirement, refusal_message,
    sha256_hex,
};
use chips_plugin::{Exit, Plugin};
use std::ffi::OsString;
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
        let Some(files) = SignedFiles::read(receipt, signature, signers, err)? else {
            return Ok(Exit::Error);
        };
        // Every file with a wrong form is named on standard error. Then there is no answer, so a
        // no is not given.
        let req = read_requirement(&requirement_text);
        if let Err(refusal) = &req {
            writeln!(
                err,
                "{}",
                refusal_message(requirement_path.display(), refusal)
            )?;
        }
        let (Some(signed), Ok(req)) = (files.parse(err)?, req) else {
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
            id: signed.item.id,
            requirement_sha256: signed.item.requirement_sha256,
            build_sha256: signed.item.build_sha256,
        };
        let check = signed.check()?;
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
            return files.print(name, out);
        }
        Ok(Exit::Fail)
    }
}
