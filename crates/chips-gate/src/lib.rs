//! The command `chips gate <folder> <build> <signers>`: says yes only when each requirement of the
//! list of `chips find` has a current receipt in the lock of `<folder>`. It reads the files that
//! chips needs, each one time, and gives the same answer for the same files.

use chips_core::{
    Check, Points, RECEIPT_PURPOSE, Signature, Signer, agreement, check_signature, open_regular,
    parse_signature, parse_signers, read_limited, sha256_hex,
};
use chips_lock::Lock;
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
    let mut lock = chips_lock::read_lock(folder, &ids);
    let signatures = read_signatures(&mut lock);
    let build_hash = open_regular(build).and_then(sha256_hex);
    let list = read_list(signers);
    // Each wrong file has its line, the lock first, then the build, then the list of signers.
    let mut wrong: Vec<String> = lock.problems.iter().map(|(_, line)| line.clone()).collect();
    let build_hash = match build_hash {
        Ok(hash) => Some(hash),
        Err(e) => {
            wrong.push(format!("{}: {e}", build.display()));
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
        let Some(stored) = lock.receipts.get(id) else {
            findings.push(format!("{id}: receipt: there is no receipt in the lock"));
            continue;
        };
        // The signature is read only when it is next to the receipt, and each one is read at most
        // once. The check uses the bytes of the receipt, as they were read.
        let (signer, reason) = match signatures.get(id) {
            None => (None, Some("there is no signature next to the receipt")),
            Some(signature) => {
                match check_signature(signature, &list, RECEIPT_PURPOSE, &stored.bytes[..])? {
                    Check::Yes(name) => (Some(name), None),
                    Check::No(reason) => (None, Some(reason.why())),
                }
            }
        };
        let receipt = Points {
            id: id.as_bytes(),
            requirement_sha256: stored.requirement_sha256.as_bytes(),
            build_sha256: stored.build_sha256.as_bytes(),
        };
        let today = Points {
            id: id.as_bytes(),
            requirement_sha256: row.sha256.as_bytes(),
            build_sha256: build_hash.as_bytes(),
        };
        let agreed = agreement(&receipt, &today, signer.is_some());
        if !agreed.requirement {
            findings.push(format!(
                "{id}: requirement: this is not the requirement of the receipt"
            ));
        }
        if !agreed.build {
            findings.push(format!("{id}: build: this is not the build of the receipt"));
        }
        if let Some(reason) = reason {
            findings.push(format!("{id}: signature: {reason}"));
        }
        if let (true, Some(name)) = (agreed.is_current(), signer) {
            yes.push(format!("{id}  {name}"));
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

/// Reads each signature that the lock names, and parses it. A signature that chips does not read
/// becomes a problem of the lock, and the problems stay in the order of the paths. The result holds
/// each good signature by the id of its receipt.
fn read_signatures(lock: &mut Lock) -> BTreeMap<String, Signature> {
    let mut signatures = BTreeMap::new();
    for (id, path) in &lock.signatures {
        let rel = format!("chips.lock/{id}.txt.sig");
        match read_signature(path) {
            Ok(signature) => {
                signatures.insert(id.clone(), signature);
            }
            Err(reason) => lock
                .problems
                .push((rel.clone(), format!("{rel}: {reason}"))),
        }
    }
    lock.problems.sort_by(|a, b| a.0.cmp(&b.0));
    signatures
}

/// Reads the signature at `path` and parses it. The error is the reason for standard error.
fn read_signature(path: &Path) -> Result<Signature, String> {
    let text = read_limited(path).map_err(|e| format!("cannot read the file: {e}"))?;
    parse_signature(&text).ok_or_else(|| "not an SSH signature of the form chips reads".to_string())
}

/// Reads the list of signers. The error is the line for standard error, which starts with the name
/// of the file as typed.
fn read_list(signers: &Path) -> Result<Vec<Signer>, String> {
    let text = read_limited(signers).map_err(|e| format!("{}: {e}", signers.display()))?;
    parse_signers(&text).ok_or_else(|| {
        format!(
            "{}: not a list of signers of the form chips reads",
            signers.display()
        )
    })
}
