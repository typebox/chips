//! The command `chips gate-with-waivers <folder> <build> <signers> <today>`: a second gate. It says
//! yes when each requirement has a current receipt, as `chips gate` says it, or a current waiver in
//! the folder `chips.waivers`. `chips gate` does not change. `<today>` is a date that the person
//! gives, because chips never asks the clock.

use chips_core::{
    Refusal, Signature, Signer, WAIVER_MAX, WAIVER_PURPOSE, is_date, is_past, read_waiver,
};
use chips_find::Row;
use chips_gate::{
    Compared, Finding, Inputs, check_signed, compare_receipt, read_inputs, write_answer,
};
use chips_lock::{
    Folder, Kind, LOCK, ReceiptValues, Stored, read_folder, read_lock, read_signatures,
};
use chips_plugin::{Exit, Plugin, report};
use std::collections::{BTreeMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips gate-with-waivers <folder> <build> <signers> <today>";

/// The names of the folders that the gates of this crate and the full gate know: the lock and the
/// waivers, as their kinds give them.
pub const KNOWN_FOLDERS: [&str; 2] = [LOCK.name, WAIVERS.name];

/// Checks `<today>` for the gate with waivers and for the full gate. When it is not a date of the
/// calendar, it writes the one line for standard error and returns `false`, so that both commands
/// say the same. The date comes before any file is read, so a wrong date stops the command at once.
///
/// # Errors
///
/// A failed write to `err`.
pub fn check_today(today: &OsStr, err: &mut dyn Write) -> io::Result<bool> {
    if is_date(today.as_encoded_bytes()) {
        return Ok(true);
    }
    writeln!(
        err,
        "today: the word is not YYYY-MM-DD, or it is not in the calendar"
    )?;
    Ok(false)
}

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
        if !check_today(today, err)? {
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
    signed: true,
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
    if is_past(waiver.values.last_date.as_bytes(), today) {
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

/// What the gate with waivers reads before it compares: the requirements of the list, the lock, the
/// waivers, and the signatures next to each of them. Each file is read one time.
pub struct Files {
    /// The requirements of the list, in the order of the bytes of their ids.
    rows: Vec<Row>,
    /// The receipts of the lock, and the problems of the lock.
    lock: Folder<ReceiptValues>,
    /// The waivers of the folder `chips.waivers`, and the problems of that folder.
    waivers: Folder<WaiverValues>,
    /// The good signatures of the receipts, by the id of the requirement.
    signatures: BTreeMap<String, Signature>,
    /// The good signatures of the waivers, by the id of the requirement.
    waiver_signatures: BTreeMap<String, Signature>,
}

impl Files {
    /// The ids of the requirements of the list.
    pub fn ids(&self) -> HashSet<&str> {
        self.rows.iter().map(|row| row.id.as_str()).collect()
    }

    /// The requirements of the list, with the fingerprint that `find` read for each one.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The line for each wrong file of the lock, and then for each wrong file of the waivers. The
    /// gate puts the other wrong files after these.
    pub fn problems(&self) -> Vec<String> {
        self.lock
            .problems
            .iter()
            .chain(&self.waivers.problems)
            .map(|(_, line)| line.clone())
            .collect()
    }
}

/// Reads the requirements of `folder`, then its lock and its waivers. When `chips find` has no
/// list, its lines are the error, and no other file is read.
///
/// # Errors
///
/// The lines for standard error, as `chips find` gives them.
pub fn read_files(folder: &Path) -> Result<Files, Vec<String>> {
    let rows = chips_find::find(folder)?;
    let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let mut lock = read_lock(folder, &ids);
    let mut waivers: Folder<WaiverValues> = read_folder(folder, &WAIVERS, &ids);
    let signatures = read_signatures(&mut lock);
    let waiver_signatures = read_signatures(&mut waivers);
    Ok(Files {
        rows,
        lock,
        waivers,
        signatures,
        waiver_signatures,
    })
}

/// The answer of the comparison of each requirement: the lines of a yes, as the id and the text
/// after it, and each point that does not agree.
pub struct Comparison {
    /// Each line of a yes, by the id of its requirement. The text comes after `<id>  `.
    pub yes: Vec<(String, String)>,
    /// Each point that makes the answer no.
    pub findings: Vec<Finding>,
}

/// Compares each requirement of `files` with the build and the signers of `inputs`, at the date
/// `today`. A requirement is good when it has a current receipt, or else a current waiver.
///
/// # Errors
///
/// The error of reading a signed file, as [`check_signed`] gives it.
pub fn compare(files: &Files, inputs: &Inputs, today: &[u8]) -> io::Result<Comparison> {
    let mut findings = Vec::new();
    let mut yes = Vec::new();
    for row in &files.rows {
        let id = row.id.as_str();
        // A receipt that is current is enough, and then the waiver is not named.
        let mut found = match compare_receipt(
            row,
            &inputs.build_sha256,
            files.lock.docs.get(id),
            files.signatures.get(id),
            &inputs.signers,
        )? {
            Compared::Current(name) => {
                yes.push((id.to_string(), name.to_string()));
                continue;
            }
            Compared::Findings(found) => found,
        };
        if let Some(waiver) = files.waivers.docs.get(id) {
            let compared = compare_waiver(
                row,
                today,
                waiver,
                files.waiver_signatures.get(id),
                &inputs.signers,
            )?;
            match compared {
                Compared::Current(name) => {
                    let (last, reason) = (&waiver.values.last_date, &waiver.values.reason);
                    let text = format!("{name}  waiver until {last}: {reason}");
                    yes.push((id.to_string(), text));
                    continue;
                }
                Compared::Findings(more) => found.extend(more),
            }
        }
        findings.extend(found);
    }
    Ok(Comparison { yes, findings })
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
    let files = match read_files(folder) {
        Ok(files) => files,
        Err(lines) => return report(err, &lines),
    };
    let mut wrong = files.problems();
    let Some(inputs) = read_inputs(build, signers, &mut wrong) else {
        return report(err, &wrong);
    };
    let found = compare(&files, &inputs, today)?;
    let yes: Vec<String> = found
        .yes
        .iter()
        .map(|(id, text)| format!("{id}  {text}"))
        .collect();
    let lines: Vec<String> = found.findings.iter().map(Finding::line).collect();
    write_answer(out, err, &yes, &lines)
}
