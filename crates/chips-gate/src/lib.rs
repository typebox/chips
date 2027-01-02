//! The command `chips gate <folder> <build> <signers>`: says yes only when each requirement of the
//! list of `chips find` has a current receipt in the lock of `<folder>`. It reads the files that
//! chips needs, each one time, and gives the same answer for the same files.
//!
//! `chips chain` shares [`read_files`], [`compare_receipt`], [`Finding`] and [`write_answer`] with
//! it. `chips gate-with-waivers` shares [`compare_receipt`], [`Finding`], [`Compared`],
//! [`read_inputs`], [`check_signed`] and [`write_answer`]. It reads its own lock and waivers in its
//! own `read_files`, with `read_lock` and `read_signatures`.

use chips_core::{
    Check, Points, RECEIPT_PURPOSE, Signature, Signer, agreement, check_signature, open_regular,
    parse_signers, read_limited, sha256_hex,
};
use chips_find::Row;
use chips_lock::{Folder, ReceiptValues, Stored, read_lock, read_signed};
use chips_plugin::{Exit, Plugin, report};
use std::collections::{BTreeMap, HashSet};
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

/// One point of a requirement that does not agree. The gate writes it as the line `<id>: <word>:
/// <reason>`, with [`Finding::line`].
pub struct Finding {
    /// The id of the requirement, such as `RQ-one-door`.
    pub id: String,
    /// The word of the point, such as `receipt` or `signature`.
    pub word: &'static str,
    /// What is wrong, in words that say no more than chips knows.
    pub reason: String,
}

impl Finding {
    /// The line for standard error: the id, a colon, a space, the word, a colon, a space and the
    /// reason.
    pub fn line(&self) -> String {
        format!("{}: {}: {}", self.id, self.word, self.reason)
    }
}

/// The answer of one comparison for one requirement: the name of the signer when the receipt or
/// the waiver is current, or each point that does not agree.
pub enum Compared<'a> {
    /// The receipt or the waiver is current, and this listed person signed that file.
    Current(&'a str),
    /// The receipt or the waiver is not current, for each of these points.
    Findings(Vec<Finding>),
}

/// The files that the gate reads after the lock: the build, as its fingerprint, and the list of
/// signers.
pub struct Inputs {
    /// The SHA-256 of the build, as 64 lowercase hex digits.
    pub build_sha256: String,
    /// The SHA-256 of the list of signers, as 64 lowercase hex digits.
    pub signers_sha256: String,
    /// The listed persons, with their keys.
    pub signers: Vec<Signer>,
}

/// The files that `chips gate` and `chips chain` read after the list of `chips find`: the lock with
/// its receipts, each good signature with its bytes, and the build and the list of signers.
pub struct Files {
    /// The lock, as [`chips_lock::read_lock`] reads it.
    pub lock: Folder<ReceiptValues>,
    /// Each good signature of the lock, by the id of its receipt, with its bytes.
    pub signatures: BTreeMap<String, Stored<Signature>>,
    /// The build and the list of signers.
    pub inputs: Inputs,
}

/// Reads the lock of `folder`, the build and the list of signers, each one time, and gives the
/// lines for standard error when one of them is wrong. The lines come in the order of `gate`: the
/// lock first, then the build, then the list of signers. `ids` holds the ids of the list.
///
/// # Errors
///
/// The lines for standard error, when a file of the lock, the build or the list of signers is wrong.
pub fn read_files(
    folder: &Path,
    ids: &HashSet<&str>,
    build: &Path,
    signers: &Path,
) -> Result<Files, Vec<String>> {
    let mut lock = read_lock(folder, ids);
    let signatures = read_signed(&mut lock);
    // Each wrong file has its line: the lock first, then the build, then the list of signers.
    let mut wrong: Vec<String> = lock.problems.iter().map(|(_, line)| line.clone()).collect();
    match read_inputs(build, signers, &mut wrong) {
        Some(inputs) => Ok(Files {
            lock,
            signatures,
            inputs,
        }),
        None => Err(wrong),
    }
}

/// Checks that a listed person signed `file` for `purpose`. The answer is the name of the signer,
/// or the reason that nobody did. `noun` names the file in that reason when there is no signature,
/// such as `receipt` or `waiver`.
///
/// # Errors
///
/// The error of reading the signed bytes. The file is in memory, so this does not happen in practice.
pub fn check_signed<'a>(
    signature: Option<&Signature>,
    signers: &'a [Signer],
    purpose: &[u8],
    file: &[u8],
    noun: &str,
) -> io::Result<Result<&'a str, String>> {
    let Some(signature) = signature else {
        return Ok(Err(format!("there is no signature next to the {noun}")));
    };
    match check_signature(signature, signers, purpose, file)? {
        Check::Yes(name) => Ok(Ok(name)),
        Check::No(reason) => Ok(Err(reason.why().to_string())),
    }
}

/// Compares the receipt of one requirement with the files of today, as `chips gate` does. `receipt`
/// is the receipt in the lock, and `signature` is the signature next to it, when chips reads one.
///
/// # Errors
///
/// The error of reading the signed bytes, as [`check_signed`].
pub fn compare_receipt<'a>(
    row: &Row,
    build_sha256: &str,
    receipt: Option<&Stored<ReceiptValues>>,
    signature: Option<&Signature>,
    signers: &'a [Signer],
) -> io::Result<Compared<'a>> {
    let Some(stored) = receipt else {
        let finding = Finding {
            id: row.id.clone(),
            word: "receipt",
            reason: "there is no receipt in the lock".into(),
        };
        return Ok(Compared::Findings(vec![finding]));
    };
    // The signature is checked with the bytes of the receipt, as they were read.
    let signed = check_signed(
        signature,
        signers,
        RECEIPT_PURPOSE,
        &stored.bytes,
        "receipt",
    )?;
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
    let agreed = agreement(&receipt, &today, signed.is_ok());
    let mut findings = Vec::new();
    let mut point = |word: &'static str, reason: String| {
        findings.push(Finding {
            id: row.id.clone(),
            word,
            reason,
        });
    };
    if !agreed.requirement {
        point(
            "requirement",
            "this is not the requirement of the receipt".into(),
        );
    }
    if !agreed.build {
        point("build", "this is not the build of the receipt".into());
    }
    if let Err(reason) = &signed {
        point("signature", reason.clone());
    }
    match signed {
        Ok(name) if findings.is_empty() => Ok(Compared::Current(name)),
        _ => Ok(Compared::Findings(findings)),
    }
}

/// Reads the build and the list of signers, each one time. Each wrong one adds its line to `wrong`,
/// after the lines that are there already. It returns the inputs when `wrong` is still empty, and
/// nothing when there is one or more lines.
pub fn read_inputs(build: &Path, signers: &Path, wrong: &mut Vec<String>) -> Option<Inputs> {
    read_inputs_from(build, signers, read_signer_bytes(signers), wrong)
}

/// The same as [`read_inputs`], when the bytes of the list of signers are read already, by
/// [`read_signer_bytes`]. The full gate reads them once, before its gate questions, and gives the
/// same bytes to each question and to this function. The lines are the same as [`read_inputs`]
/// gives: the build first, then the list.
pub fn read_inputs_from(
    build: &Path,
    signers: &Path,
    signer_bytes: Result<Vec<u8>, String>,
    wrong: &mut Vec<String>,
) -> Option<Inputs> {
    let build_sha256 = read_build(build);
    let signers = signer_bytes.and_then(|text| {
        // The bytes are in memory, so the fingerprint is read from them and no file is opened.
        let fingerprint =
            sha256_hex(&text[..]).map_err(|e| format!("{}: {e}", signers.display()))?;
        parse_signer_list(signers, &text).map(|list| (fingerprint, list))
    });
    match (build_sha256, signers) {
        (Ok(build_sha256), Ok((signers_sha256, signers))) if wrong.is_empty() => Some(Inputs {
            build_sha256,
            signers_sha256,
            signers,
        }),
        (build_sha256, signers) => {
            wrong.extend(build_sha256.err());
            wrong.extend(signers.err());
            None
        }
    }
}

/// Writes the answer of a gate whose files are all read. When there are findings, each of their
/// lines goes to standard error and the answer is no, with exit 1. Otherwise each line of `yes`
/// goes to standard output and the answer is yes, with exit 0.
///
/// # Errors
///
/// A failed write to `out` or `err`.
pub fn write_answer(
    out: &mut dyn Write,
    err: &mut dyn Write,
    yes: &[String],
    findings: &[String],
) -> io::Result<Exit> {
    if !findings.is_empty() {
        for line in findings {
            writeln!(err, "{line}")?;
        }
        return Ok(Exit::Fail);
    }
    for line in yes {
        writeln!(out, "{line}")?;
    }
    Ok(Exit::Pass)
}

/// Reads the build, which is a file of any size: it is read in parts, and the answer is its
/// fingerprint. The error is the line for standard error, which starts with the path as typed.
fn read_build(build: &Path) -> Result<String, String> {
    open_regular(build)
        .and_then(sha256_hex)
        .map_err(|e| format!("{}: {e}", build.display()))
}

/// Reads the bytes of the list of signers, which has at most 1 MiB. The error is the line for
/// standard error, which starts with the name of the file as typed. The full gate reads the bytes
/// once, and gives them to its gate questions as well.
///
/// # Errors
///
/// The line for standard error, when the file cannot be read or it is too large.
pub fn read_signer_bytes(signers: &Path) -> Result<Vec<u8>, String> {
    read_limited(signers).map_err(|e| format!("{}: {e}", signers.display()))
}

/// Reads the list of signers from the bytes of its file. The error is the line for standard error.
///
/// # Errors
///
/// The line for standard error, when the bytes are not a list of signers of the form chips reads.
fn parse_signer_list(signers: &Path, text: &[u8]) -> Result<Vec<Signer>, String> {
    parse_signers(text).ok_or_else(|| {
        format!(
            "{}: not a list of signers of the form chips reads",
            signers.display()
        )
    })
}

/// Gives the answer of the gate. The requirements come first, as `chips find` reads them, and when
/// it has no list, its messages are the only ones. Then the lock, the build and the list of signers
/// are read, and when one of them is wrong there is no answer. Otherwise each requirement is
/// compared, and the answer is yes or no.
fn gate(
    folder: &Path,
    build: &Path,
    signers: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    let rows = match chips_find::find(folder) {
        Ok(rows) => rows,
        Err(lines) => return report(err, &lines),
    };
    let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let Files {
        lock,
        signatures,
        inputs,
    } = match read_files(folder, &ids, build, signers) {
        Ok(files) => files,
        Err(lines) => return report(err, &lines),
    };
    let mut findings = Vec::new();
    let mut yes = Vec::new();
    for row in &rows {
        let id = row.id.as_str();
        match compare_receipt(
            row,
            &inputs.build_sha256,
            lock.docs.get(id),
            signatures.get(id).map(|signed| &signed.values),
            &inputs.signers,
        )? {
            Compared::Current(name) => yes.push(format!("{id}  {name}")),
            Compared::Findings(found) => findings.extend(found),
        }
    }
    let lines: Vec<String> = findings.iter().map(Finding::line).collect();
    write_answer(out, err, &yes, &lines)
}
