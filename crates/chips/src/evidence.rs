//! The command `chips evidence <requirement> <build> <verdict> <tool> <tool-version>`: prints an
//! item of evidence, six plain lines that say which requirement and which build a verdict is for.

use chips_core::{
    MAX_LEN, evidence_line, file_bytes, open_regular, read_requirement, refusal_message, sha256_hex,
};
use chips_plugin::{Exit, Plugin};
use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips evidence <requirement> <build> <verdict> <tool> <tool-version>";

/// The plugin of `chips evidence`.
pub struct Evidence;

impl Plugin for Evidence {
    fn name(&self) -> &'static str {
        "evidence"
    }

    fn summary(&self) -> &'static str {
        "Print an item of evidence: a verdict with its requirement, its build and its tool"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [requirement, build, verdict, tool, version] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        // The values are checked before a file is read, so a wrong value has no file to blame.
        let verdict = match verdict.to_str() {
            Some(v @ ("pass" | "fail")) => v,
            _ => return value_refusal(err, "verdict", "it is not pass or fail"),
        };
        let tool = match plain(tool) {
            Ok(text) => text,
            Err(reason) => return value_refusal(err, "tool", reason),
        };
        let version = match plain(version) {
            Ok(text) => text,
            Err(reason) => return value_refusal(err, "tool-version", reason),
        };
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
        let build_path = Path::new(build);
        let build_hash = match open_regular(build_path).and_then(sha256_hex) {
            Ok(hash) => hash,
            Err(e) => {
                writeln!(err, "{}: {e}", build_path.display())?;
                return Ok(Exit::Error);
            }
        };
        let requirement_hash = sha256_hex(&requirement_text[..])?;
        put(out, "requirement", req.id)?;
        put(out, "requirement-sha256", requirement_hash.as_bytes())?;
        put(out, "build-sha256", build_hash.as_bytes())?;
        put(out, "verdict", verdict.as_bytes())?;
        put(out, "tool", tool)?;
        put(out, "tool-version", version)?;
        // A fail is good evidence too, so it ends with the same exit code as a pass.
        Ok(Exit::Pass)
    }
}

/// The value of a tool or of a version, when it is UTF-8 and has the limits of a title. Otherwise
/// the reason, in words.
fn plain(value: &OsStr) -> Result<&[u8], &'static str> {
    let Some(text) = value.to_str() else {
        return Err("it is not UTF-8");
    };
    if text.is_empty() {
        return Err("it is empty");
    }
    // Only the check matters here, so the line is made and dropped. Its name is four bytes.
    let mut line = vec![0; text.len() + 7];
    match evidence_line(b"tool", text.as_bytes(), &mut line) {
        Some(_) => Ok(text.as_bytes()),
        None => Err("it has a character or a form that a title cannot have"),
    }
}

/// Writes why a value is wrong, and ends with [`Exit::Usage`], because the command line is wrong.
fn value_refusal(err: &mut dyn Write, name: &str, reason: &str) -> io::Result<Exit> {
    writeln!(err, "{name}: {reason}")?;
    Ok(Exit::Usage)
}

/// Writes one line of the item: the name, then the value.
fn put(out: &mut dyn Write, name: &str, value: &[u8]) -> io::Result<()> {
    let mut line = vec![0; name.len() + value.len() + 3];
    let n = evidence_line(name.as_bytes(), value, &mut line)
        .ok_or_else(|| io::Error::other(format!("cannot make the line {name}")))?;
    out.write_all(&line[..n])
}
