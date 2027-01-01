//! The command `chips gate-with-waivers <folder> <build> <signers> <today>`: a second gate. It says
//! yes when each requirement has a current receipt, as `chips gate` says it, or a current waiver in
//! the folder `chips.waivers`. `chips gate` does not change. `<today>` is a date that the person
//! gives, because chips never asks the clock.

use chips_core::{
    Check, Refusal, Signature, Signer, WAIVER_MAX, WAIVER_PURPOSE, check_signature, is_date,
    read_waiver,
};
use chips_find::Row;
use chips_gate::{Finding, Judged, judge_receipt, read_build, read_list};
use chips_lock::{Kind, Stored, read_folder, read_lock, read_signatures};
use chips_plugin::{Exit, Plugin, report};
use std::collections::HashSet;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips gate-with-waivers <folder> <build> <signers> <today>";

/// The plugin of `chips gate-with-waivers`.
pub struct GateWithWaivers;

impl Plugin for GateWithWaivers {
    fn name(&self) -> &'static str {
        "gate-with-waivers"
    }

    fn summary(&self) -> &'static str {
        "Say yes when each requirement has a current receipt, or a current waiver"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, build, signers, today] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        // The date comes before any file is read, so that a wrong date stops the command at once.
        if !is_date(today.as_encoded_bytes()) {
            writeln!(
                err,
                "today: the word is not a date in the calendar, as YYYY-MM-DD"
            )?;
            return Ok(Exit::Usage);
        }
        gate(
            Path::new(folder),
            Path::new(build),
            Path::new(signers),
            today.as_encoded_bytes(),
            out,
            err,
        )
    }
}

/// The values of a waiver of the folder `chips.waivers`, as the gate compares them.
pub struct WaiverValues {
    /// The SHA-256 of the requirement, as the waiver has it: 64 lowercase hex digits.
    pub requirement_sha256: String,
    /// The reason of the waiver, in the words of the person who wrote it.
    pub reason: String,
    /// The last date of the waiver, as `YYYY-MM-DD`.
    pub last_date: String,
}

/// The kind of the folder `chips.waivers`: one waiver for each requirement, read as a receipt is.
const WAIVERS: Kind<WaiverValues> = Kind {
    name: "chips.waivers",
    noun: "waiver",
    holds: "the waivers",
    max: WAIVER_MAX,
    read: read_waiver_values,
};

/// The values of a waiver, read from its bytes. The waiver must be for the requirement `id`.
fn read_waiver_values(text: &[u8], id: &str) -> Result<WaiverValues, Refusal> {
    let waiver = read_waiver(text)?;
    if waiver.requirement != id.as_bytes() {
        return Err(Refusal::Document("the waiver is for another requirement"));
    }
    Ok(WaiverValues {
        requirement_sha256: String::from_utf8_lossy(waiver.requirement_sha256).into_owned(),
        reason: String::from_utf8_lossy(waiver.reason).into_owned(),
        last_date: String::from_utf8_lossy(waiver.last_date).into_owned(),
    })
}

/// Judges the waiver of one requirement at the date `today`: the requirement must still have its
/// fingerprint, a listed person must have signed the waiver, and the last date must not be past.
/// The last date counts on that day, so the waiver is past only when it is before `today`.
fn judge_waiver<'a>(
    row: &Row,
    today: &[u8],
    waiver: &Stored<WaiverValues>,
    signature: Option<&Signature>,
    signers: &'a [Signer],
) -> io::Result<Judged<'a>> {
    let (signer, reason) = match signature {
        None => (
            None,
            Some("there is no signature next to the waiver".to_string()),
        ),
        Some(signature) => {
            match check_signature(signature, signers, WAIVER_PURPOSE, &waiver.bytes[..])? {
                Check::Yes(name) => (Some(name), None),
                Check::No(reason) => (None, Some(reason.why().to_string())),
            }
        }
    };
    let mut findings = Vec::new();
    if waiver.values.requirement_sha256 != row.sha256 {
        findings.push(Finding {
            word: "waiver-requirement",
            reason: "this is not the requirement of the waiver".into(),
        });
    }
    if let Some(reason) = reason {
        findings.push(Finding {
            word: "waiver-signature",
            reason,
        });
    }
    // Two dates of the calendar are in the order of their bytes, so `<` tells which is earlier.
    if waiver.values.last_date.as_bytes() < today {
        findings.push(Finding {
            word: "waiver-last-date",
            reason: format!("the last date was {}", waiver.values.last_date),
        });
    }
    match signer {
        Some(name) if findings.is_empty() => Ok(Judged::Current(name)),
        _ => Ok(Judged::Findings(findings)),
    }
}

/// Gives the answer of the gate with waivers. The documents come first: the lock, then the
/// waivers, then the build and the list of signers. When one of them is wrong there is no answer.
/// Otherwise each requirement has a receipt, or a waiver, or it stops the release.
fn gate(
    folder: &Path,
    build: &Path,
    signers: &Path,
    today: &[u8],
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
    let mut waivers = read_folder(folder, &WAIVERS, &ids);
    let signatures = read_signatures(&mut lock);
    let waiver_signatures = read_signatures(&mut waivers);
    let build_hash = read_build(build);
    let list = read_list(signers);
    // Each wrong file has its line: the lock, then the waivers, then the build, then the signers.
    let mut wrong: Vec<String> = lock
        .problems
        .iter()
        .chain(&waivers.problems)
        .map(|(_, line)| line.clone())
        .collect();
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
        // A receipt that is current is enough, and then the waiver is not named.
        let mut found = match judge_receipt(
            row,
            &build_hash,
            lock.docs.get(id),
            signatures.get(id),
            &list,
        )? {
            Judged::Current(name) => {
                yes.push(format!("{id}  {name}"));
                continue;
            }
            Judged::Findings(found) => found,
        };
        if let Some(waiver) = waivers.docs.get(id) {
            match judge_waiver(row, today, waiver, waiver_signatures.get(id), &list)? {
                Judged::Current(name) => {
                    let (last, reason) = (&waiver.values.last_date, &waiver.values.reason);
                    yes.push(format!("{id}  {name}  waiver until {last}: {reason}"));
                    continue;
                }
                Judged::Findings(more) => found.extend(more),
            }
        }
        findings.extend(
            found
                .iter()
                .map(|f| format!("{id}: {}: {}", f.word, f.reason)),
        );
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
