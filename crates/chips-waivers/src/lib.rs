//! The command `chips gate-with-waivers <folder> <build> <signers> <today>`: a second gate. It says
//! yes when each requirement has a current receipt, as `chips gate` says it, or a current waiver in
//! the folder `chips.waivers`. `chips gate` does not change. `<today>` is a date that the person
//! gives, because chips never asks the clock.

use chips_core::{Refusal, Signature, Signer, WAIVER_MAX, WAIVER_PURPOSE, is_date, read_waiver};
use chips_find::Row;
use chips_gate::{Compared, Finding, check_signed, compare_receipt, read_inputs, write_answer};
use chips_lock::{Folder, Kind, Stored, read_folder, read_lock, read_signatures};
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
            let line = "today: the word is not YYYY-MM-DD, or it is not in the calendar";
            writeln!(err, "{line}")?;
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
struct WaiverValues {
    /// The SHA-256 of the requirement, as the waiver has it: 64 lowercase hex digits.
    requirement_sha256: String,
    /// The reason of the waiver, in the words of the person who wrote it.
    reason: String,
    /// The last date of the waiver, as `YYYY-MM-DD`.
    last_date: String,
}

/// The kind of the folder `chips.waivers`: one waiver for each requirement, read as a receipt is.
const WAIVERS: Kind<WaiverValues> = Kind {
    name: "chips.waivers",
    noun: "waiver",
    words: "the waivers folder",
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

/// Compares the waiver of one requirement with the files of today, at the date `today`: the
/// requirement must still have its fingerprint, a listed person must have signed the waiver, and
/// the last date must not be past. The last date counts on that day, so the waiver is past only
/// when it is before `today`.
fn compare_waiver<'a>(
    row: &Row,
    today: &[u8],
    waiver: &Stored<WaiverValues>,
    signature: Option<&Signature>,
    signers: &'a [Signer],
) -> io::Result<Compared<'a>> {
    let signed = check_signed(signature, signers, WAIVER_PURPOSE, &waiver.bytes, "waiver")?;
    let mut findings = Vec::new();
    let mut point = |word: &'static str, reason: String| {
        findings.push(Finding {
            id: row.id.clone(),
            word,
            reason,
        });
    };
    if waiver.values.requirement_sha256 != row.sha256 {
        point(
            "waiver-requirement",
            "this is not the requirement of the waiver".into(),
        );
    }
    if let Err(reason) = &signed {
        point("waiver-signature", reason.clone());
    }
    // Two dates of the calendar are in the order of their bytes, so `<` tells which is earlier.
    if waiver.values.last_date.as_bytes() < today {
        point(
            "waiver-last-date",
            format!("the last date was {}", waiver.values.last_date),
        );
    }
    match signed {
        Ok(name) if findings.is_empty() => Ok(Compared::Current(name)),
        _ => Ok(Compared::Findings(findings)),
    }
}

/// Gives the answer of the gate with waivers. The requirements come first, as `chips find` reads
/// them, and when it has no list, its messages are the only ones. Then the lock, the waivers, the
/// build and the list of signers are read, and when one of them is wrong there is no answer.
/// Otherwise each requirement has a current receipt, or a current waiver, or it stops the release.
fn gate(
    folder: &Path,
    build: &Path,
    signers: &Path,
    today: &[u8],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    let rows = match chips_find::find(folder) {
        Ok(rows) => rows,
        Err(lines) => return report(err, &lines),
    };
    let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let mut lock = read_lock(folder, &ids);
    let mut waivers: Folder<WaiverValues> = read_folder(folder, &WAIVERS, &ids);
    let signatures = read_signatures(&mut lock);
    let waiver_signatures = read_signatures(&mut waivers);
    // Each wrong file has its line: the lock, then the waivers, then the build, then the signers.
    let mut wrong: Vec<String> = lock
        .problems
        .iter()
        .chain(&waivers.problems)
        .map(|(_, line)| line.clone())
        .collect();
    let Some(inputs) = read_inputs(build, signers, &mut wrong) else {
        return report(err, &wrong);
    };
    let mut findings = Vec::new();
    let mut yes = Vec::new();
    for row in &rows {
        let id = row.id.as_str();
        // A receipt that is current is enough, and then the waiver is not named.
        let mut found = match compare_receipt(
            row,
            &inputs.build_sha256,
            lock.docs.get(id),
            signatures.get(id),
            &inputs.signers,
        )? {
            Compared::Current(name) => {
                yes.push(format!("{id}  {name}"));
                continue;
            }
            Compared::Findings(found) => found,
        };
        if let Some(waiver) = waivers.docs.get(id) {
            let compared = compare_waiver(
                row,
                today,
                waiver,
                waiver_signatures.get(id),
                &inputs.signers,
            )?;
            match compared {
                Compared::Current(name) => {
                    let (last, reason) = (&waiver.values.last_date, &waiver.values.reason);
                    yes.push(format!("{id}  {name}  waiver until {last}: {reason}"));
                    continue;
                }
                Compared::Findings(more) => found.extend(more),
            }
        }
        findings.extend(found);
    }
    write_answer(out, err, &yes, &findings)
}
