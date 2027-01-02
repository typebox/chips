//! The command `chips chain <folder> <build> <signers> <id>`: says what stands behind the yes of
//! `chips gate` for one requirement: the requirement, the build, the receipt, its signature and the
//! signer. It shares with `chips gate` the reading of the files, [`read_files`], and the comparison
//! of one receipt, [`compare_receipt`]. It has its own search for the requirement and its own lines.
//! Each file is opened one time.

use chips_core::{is_id, sha256_hex};
use chips_find::Row;
use chips_gate::{Compared, Files, Finding, compare_receipt, read_files, write_answer};
use chips_plugin::{Exit, Plugin, report};
use std::collections::HashSet;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips chain <folder> <build> <signers> <id>";

/// The plugin of `chips chain`.
pub struct Chain;

impl Plugin for Chain {
    fn name(&self) -> &'static str {
        "chain"
    }

    fn summary(&self) -> &'static str {
        "Show what stands behind the yes of one requirement: its receipt, its signature and its signer"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder, build, signers, id] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        chain(
            Path::new(folder),
            Path::new(build),
            Path::new(signers),
            id,
            out,
            err,
        )
    }
}

/// Gives the answer of the chain for `id`. The steps come in this order, and the first one that
/// goes wrong ends the answer: the id has the form of an id, `chips find` has a list, the list has
/// the id, and then the lock, the build and the list of signers are clear. Only then is the receipt
/// of the id compared, with the same function as `chips gate`.
fn chain(
    folder: &Path,
    build: &Path,
    signers: &Path,
    id: &OsString,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    // The id is read before any file, so a wrong form is the only line, with no file read.
    let Some(id) = id
        .to_str()
        .filter(|text| is_id(text.as_bytes()))
        .map(str::to_owned)
    else {
        writeln!(err, "id: not the form of an id, such as RQ-one-door")?;
        return Ok(Exit::Usage);
    };
    let rows = match chips_find::find(folder) {
        Ok(rows) => rows,
        Err(lines) => return report(err, &lines),
    };
    let Some(row) = rows.iter().find(|row| row.id == id) else {
        let line = format!("{id}: there is no requirement with this id in the list");
        return report(err, &[line]);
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
    let compared = compare_receipt(
        row,
        &inputs.build_sha256,
        lock.docs.get(&id),
        signatures.get(&id).map(|signed| &signed.values),
        &inputs.signers,
    )?;
    let name = match compared {
        Compared::Current(name) => name,
        Compared::Findings(found) => {
            let lines: Vec<String> = found.iter().map(Finding::line).collect();
            return write_answer(out, err, &[], &lines);
        }
    };
    // A current receipt has its document and its signature in the lock, so both are there.
    let (Some(receipt), Some(signature)) = (lock.docs.get(&id), signatures.get(&id)) else {
        return Err(io::Error::other(
            "a current receipt has no receipt or no signature in the lock",
        ));
    };
    let yes = lines(
        row,
        &inputs.build_sha256,
        &inputs.signers_sha256,
        name,
        receipt,
        signature,
    )?;
    write_answer(out, err, &yes, &[])
}

/// The lines of a yes, in the order that `RQ-chain-shows-what-stands-behind-a-yes` gives them. The
/// fingerprints of the receipt and of the signature are taken from the bytes that were read.
///
/// # Errors
///
/// The error of the fingerprint, which reads the bytes in memory.
fn lines(
    row: &Row,
    build_sha256: &str,
    signers_sha256: &str,
    signer: &str,
    receipt: &chips_lock::Stored<chips_lock::ReceiptValues>,
    signature: &chips_lock::Stored<chips_core::Signature>,
) -> io::Result<Vec<String>> {
    let id = &row.id;
    let lock = chips_lock::LOCK.name;
    Ok(vec![
        format!("requirement: {id}"),
        format!("requirement-file: {}", row.path),
        format!("requirement-sha256: {}", row.sha256),
        format!("build-sha256: {build_sha256}"),
        format!("verdict: {}", receipt.values.verdict),
        format!("tool: {}", receipt.values.tool),
        format!("tool-version: {}", receipt.values.tool_version),
        format!("receipt-file: {lock}/{id}.txt"),
        format!("receipt-sha256: {}", sha256_hex(&receipt.bytes[..])?),
        format!("signature-file: {lock}/{id}.txt.sig"),
        format!("signature-sha256: {}", sha256_hex(&signature.bytes[..])?),
        format!("signer: {signer}"),
        format!("signers-sha256: {signers_sha256}"),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A folder for one test, below the target folder of this build. A test removes its folder
    /// only when it passes, so a failing test leaves its files to be read.
    fn test_folder(name: &str) -> std::path::PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/chain-tests");
        folder.join(name)
    }

    /// Writes the requirement `id` below the folder `docs` of `folder`.
    fn write_requirement(folder: &Path, id: &str) {
        let requirements = folder.join("docs/epics/house/requirements");
        fs::create_dir_all(&requirements).unwrap();
        let text = format!("---\nid: {id}\ntitle: A Title\n---\nThe house has it.\n");
        fs::write(requirements.join(format!("{id}.md")), text).unwrap();
    }

    /// Makes a folder for a test with two requirements, `RQ-one-door` and `RQ-window`, with neither
    /// receipt. It has an empty lock, a build, and a list of signers with nobody in it.
    fn folder_with_two_requirements(name: &str) -> std::path::PathBuf {
        let folder = test_folder(name);
        let _ = fs::remove_dir_all(&folder);
        write_requirement(&folder, "RQ-one-door");
        write_requirement(&folder, "RQ-window");
        fs::create_dir_all(folder.join("chips.lock")).unwrap();
        fs::write(folder.join("app"), "the program\n").unwrap();
        fs::write(folder.join("signers"), "# nobody yet\n").unwrap();
        folder
    }

    /// Runs the chain on `folder`, with its build and its list of signers, for the id `id`. It gives
    /// the exit, stdout and stderr.
    fn call(folder: &Path, id: &str) -> (Exit, String, String) {
        let args = vec![
            folder.as_os_str().to_os_string(),
            folder.join("app").into_os_string(),
            folder.join("signers").into_os_string(),
            OsString::from(id),
        ];
        run_with(&args)
    }

    /// Runs the chain with these words after `chips chain`, which need not be four. It gives the
    /// exit, stdout and stderr.
    fn run_with_words(words: &[&str]) -> (Exit, String, String) {
        let args: Vec<OsString> = words.iter().map(OsString::from).collect();
        run_with(&args)
    }

    fn run_with(args: &[OsString]) -> (Exit, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = Chain.run(args, &mut out, &mut err).unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (exit, text(out), text(err))
    }

    #[test]
    fn help_is_the_usage_with_no_other_word() {
        let (exit, out, err) = run_with_words(&["--help"]);
        assert_eq!(exit, Exit::Pass);
        assert!(out.starts_with(&format!("Usage: {USAGE}\n")));
        assert_eq!(err, "");
    }

    #[test]
    fn an_id_of_another_form_is_the_only_line_and_no_file_is_read() {
        // This folder, its build and its list do not exist: a read of any of them would fail
        // with another line, or with exit 3, so the exit 2 shows that none was read.
        let folder = test_folder("never-made");
        assert!(!folder.exists());
        let (exit, out, err) = call(&folder, "help");
        assert_eq!(exit, Exit::Usage);
        assert_eq!(out, "");
        assert!(err.starts_with("id: "), "{err}");
        assert_eq!(err.lines().count(), 1);
    }

    #[test]
    fn an_id_that_is_not_in_the_list_is_one_line_and_no_finding() {
        let folder = folder_with_two_requirements("not-in-list");
        let (exit, out, err) = call(&folder, "RQ-back-door");
        assert_eq!(exit, Exit::Error);
        assert_eq!(out, "");
        assert_eq!(
            err,
            "RQ-back-door: there is no requirement with this id in the list\n"
        );
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_requirement_with_no_receipt_names_only_its_own_finding() {
        // RQ-window has no receipt either, and its finding must not appear in the answer for
        // RQ-one-door.
        let folder = folder_with_two_requirements("no-receipt");
        let (exit, out, err) = call(&folder, "RQ-one-door");
        assert_eq!(exit, Exit::Fail);
        assert_eq!(out, "");
        assert_eq!(
            err,
            "RQ-one-door: receipt: there is no receipt in the lock\n"
        );
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_wrong_receipt_of_another_requirement_means_no_answer() {
        // RQ-window is in the list, so its receipt is read, and it is refused for its content.
        // The answer for RQ-one-door has no answer either.
        let folder = folder_with_two_requirements("other-broken");
        fs::write(folder.join("chips.lock/RQ-window.txt"), "not a receipt\n").unwrap();
        let (exit, out, err) = call(&folder, "RQ-one-door");
        assert_eq!(exit, Exit::Error);
        assert_eq!(out, "");
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(
            err.starts_with("chips.lock/RQ-window.txt:1: the first line is not receipt: 1"),
            "{err}"
        );
        fs::remove_dir_all(&folder).unwrap();
    }
}
