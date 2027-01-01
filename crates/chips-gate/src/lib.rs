//! The command `chips gate <folder> <build> <signers>`: says yes only when each requirement of the
//! list of `chips find` has a current receipt in the lock of `<folder>`. It reads the files that
//! chips needs, each one time, and gives the same answer for the same files. The rule of one
//! requirement, [`judge_receipt`], is also the rule of `chips gate-with-waivers`.

use chips_core::{
    Check, Points, RECEIPT_PURPOSE, Signature, Signer, agreement, check_signature, open_regular,
    parse_signers, read_limited, sha256_hex,
};
use chips_find::Row;
use chips_lock::{ReceiptValues, Stored, read_lock, read_signatures};
use chips_plugin::{Exit, Plugin, report};
use std::collections::HashSet;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips gate <folder> <build> <signers>";

/// The plugin of `chips gate`.
pub struct Gate;

impl Plugin for Gate {
    fn name(&self) -> &'static str {
        "gate"
    }

    fn summary(&self) -> &'static str {
        "Say yes when each requirement has a current receipt for this build"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, build, signers] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        gate(
            Path::new(folder),
            Path::new(build),
            Path::new(signers),
            out,
            err,
        )
    }
}

/// One point of a requirement that does not agree: a word for the point, and a reason. The gate
/// writes it as `<id>: <word>: <reason>`.
pub struct Finding {
    /// The word of the point, such as `receipt` or `signature`.
    pub word: &'static str,
    /// What is wrong, in words that say no more than chips knows.
    pub reason: String,
}

/// The answer of one judge for one requirement: the name of the signer when the requirement is
/// current, or each point that does not agree.
pub enum Judged<'a> {
    /// The requirement is current, and this listed person signed it.
    Current(&'a str),
    /// The requirement is not current, for each of these points.
    Findings(Vec<Finding>),
}

/// Judges the receipt of one requirement, as `chips gate` does. `receipt` is the receipt in the
/// lock, and `signature` is the signature next to it, when chips reads one. The build is given by
/// its fingerprint, and the list of signers by its names and keys.
///
/// # Errors
///
/// The error of reading the signed bytes. The receipt is in memory, so this does not happen in
/// practice.
pub fn judge_receipt<'a>(
    row: &Row,
    build_sha256: &str,
    receipt: Option<&Stored<ReceiptValues>>,
    signature: Option<&Signature>,
    signers: &'a [Signer],
) -> io::Result<Judged<'a>> {
    let Some(stored) = receipt else {
        let finding = Finding {
            word: "receipt",
            reason: "there is no receipt in the lock".into(),
        };
        return Ok(Judged::Findings(vec![finding]));
    };
    // The signature is checked with the bytes of the receipt, as they were read.
    let (signer, reason) = match signature {
        None => (None, Some("there is no signature next to the receipt")),
        Some(signature) => {
            match check_signature(signature, signers, RECEIPT_PURPOSE, &stored.bytes[..])? {
                Check::Yes(name) => (Some(name), None),
                Check::No(reason) => (None, Some(reason.why())),
            }
        }
    };
    let receipt = Points {
        id: row.id.as_bytes(),
        requirement_sha256: stored.values.requirement_sha256.as_bytes(),
        build_sha256: stored.values.build_sha256.as_bytes(),
    };
    let today = Points {
        id: row.id.as_bytes(),
        requirement_sha256: row.sha256.as_bytes(),
        build_sha256: build_sha256.as_bytes(),
    };
    let agreed = agreement(&receipt, &today, signer.is_some());
    let mut findings = Vec::new();
    if !agreed.requirement {
        findings.push(Finding {
            word: "requirement",
            reason: "this is not the requirement of the receipt".into(),
        });
    }
    if !agreed.build {
        findings.push(Finding {
            word: "build",
            reason: "this is not the build of the receipt".into(),
        });
    }
    if let Some(reason) = reason {
        findings.push(Finding {
            word: "signature",
            reason: reason.into(),
        });
    }
    match signer {
        Some(name) if findings.is_empty() => Ok(Judged::Current(name)),
        _ => Ok(Judged::Findings(findings)),
    }
}

/// Reads the build, which is a file of any size: it is read in parts, and the answer is its
/// fingerprint. The error is the line for standard error, which starts with the path as typed.
pub fn read_build(build: &Path) -> Result<String, String> {
    open_regular(build)
        .and_then(sha256_hex)
        .map_err(|e| format!("{}: {e}", build.display()))
}

/// Reads the list of signers. The error is the line for standard error, which starts with the name
/// of the file as typed.
pub fn read_list(signers: &Path) -> Result<Vec<Signer>, String> {
    let text = read_limited(signers).map_err(|e| format!("{}: {e}", signers.display()))?;
    parse_signers(&text).ok_or_else(|| {
        format!(
            "{}: not a list of signers of the form chips reads",
            signers.display()
        )
    })
}

/// Gives the answer of the gate. The documents come first. Then each file of the lock, the build
/// and the list of signers are read, and when one of them is wrong there is no answer. Otherwise
/// each requirement is judged, and the answer is yes or no.
fn gate(
    folder: &Path,
    build: &Path,
    signers: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    // The list of day 9 comes first. When it has no list, its messages are the only ones.
    let rows = match chips_find::find(folder) {
        Ok(rows) => rows,
        Err(lines) => return report(err, &lines),
    };
    let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let mut lock = read_lock(folder, &ids);
    let signatures = read_signatures(&mut lock);
    let build_hash = read_build(build);
    let list = read_list(signers);
    // Each wrong file has its line, the lock first, then the build, then the list of signers.
    let mut wrong: Vec<String> = lock.problems.iter().map(|(_, line)| line.clone()).collect();
    let build_hash = match build_hash {
        Ok(hash) => Some(hash),
        Err(line) => {
            wrong.push(line);
            None
        }
    };
    let list = match list {
        Ok(list) => Some(list),
        Err(line) => {
            wrong.push(line);
            None
        }
    };
    let (Some(build_hash), Some(list), true) = (build_hash, list, wrong.is_empty()) else {
        return report(err, &wrong);
    };
    let mut findings = Vec::new();
    let mut yes = Vec::new();
    for row in &rows {
        let id = row.id.as_str();
        match judge_receipt(
            row,
            &build_hash,
            lock.docs.get(id),
            signatures.get(id),
            &list,
        )? {
            Judged::Current(name) => yes.push(format!("{id}  {name}")),
            Judged::Findings(found) => {
                findings.extend(
                    found
                        .iter()
                        .map(|f| format!("{id}: {}: {}", f.word, f.reason)),
                );
            }
        }
    }
    if !findings.is_empty() {
        for line in &findings {
            writeln!(err, "{line}")?;
        }
        return Ok(Exit::Fail);
    }
    for line in &yes {
        writeln!(out, "{line}")?;
    }
    Ok(Exit::Pass)
}
