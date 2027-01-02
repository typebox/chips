//! The command `chips chain <folder> <build> <signers> <id>`: says what stands behind the yes of
//! `chips gate` for one requirement: the requirement, the build, the receipt, its signature and the
//! signer. It gives the answer of `chips gate` for this id, and it reads the files with the same
//! functions, so the two cannot disagree. Each file is opened one time.

use chips_core::{is_id, sha256_of};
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
    );
    write_answer(out, err, &yes, &[])
}

/// The lines of a yes, in the order that `RQ-chain-shows-what-stands-behind-a-yes` gives them.
fn lines(
    row: &Row,
    build_sha256: &str,
    signers_sha256: &str,
    signer: &str,
    receipt: &chips_lock::Stored<chips_lock::ReceiptValues>,
    signature: &chips_lock::Stored<chips_core::Signature>,
) -> Vec<String> {
    let id = &row.id;
    let lock = chips_lock::LOCK.name;
    vec![
        format!("requirement: {id}"),
        format!("requirement-file: {}", row.path),
        format!("requirement-sha256: {}", row.sha256),
        format!("build-sha256: {build_sha256}"),
        format!("verdict: {}", receipt.values.verdict),
        format!("tool: {}", receipt.values.tool),
        format!("tool-version: {}", receipt.values.tool_version),
        format!("receipt-file: {lock}/{id}.txt"),
        format!("receipt-sha256: {}", sha256_of(&receipt.bytes)),
        format!("signature-file: {lock}/{id}.txt.sig"),
        format!("signature-sha256: {}", sha256_of(&signature.bytes)),
        format!("signer: {signer}"),
        format!("signers-sha256: {signers_sha256}"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A folder for one test, below the target folder of this build. It is removed at the end.
    fn test_folder(name: &str) -> std::path::PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp-haiku/chain");
        folder.join(name)
    }

    /// Makes a folder with one requirement, `RQ-one-door`, an empty lock, a build and a list of
    /// signers with nobody in it.
    fn folder_with_a_door(name: &str) -> std::path::PathBuf {
        let folder = test_folder(name);
        let _ = fs::remove_dir_all(&folder);
        let requirements = folder.join("docs/epics/house/requirements");
        fs::create_dir_all(&requirements).unwrap();
        fs::write(
            requirements.join("RQ-one-door.md"),
            "---\nid: RQ-one-door\ntitle: A Door\n---\nThe house has a door.\n",
        )
        .unwrap();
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
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = Chain.run(&args, &mut out, &mut err).unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (exit, text(out), text(err))
    }

    /// Runs the chain with one word only, as `chips chain --help` does.
    fn call_words(words: &[&str]) -> (Exit, String, String) {
        let args: Vec<OsString> = words.iter().map(OsString::from).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = Chain.run(&args, &mut out, &mut err).unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (exit, text(out), text(err))
    }

    #[test]
    fn help_is_the_usage_with_no_other_word() {
        let (exit, out, err) = call_words(&["--help"]);
        assert_eq!(exit, Exit::Pass);
        assert!(out.starts_with(&format!("Usage: {USAGE}\n")));
        assert_eq!(err, "");
    }

    #[test]
    fn an_id_of_another_form_is_the_only_line_and_no_file_is_read() {
        let folder = folder_with_a_door("id-form");
        let (exit, out, err) = call(&folder, "help");
        assert_eq!(exit, Exit::Usage);
        assert_eq!(out, "");
        assert!(err.starts_with("id: "), "{err}");
        assert_eq!(err.lines().count(), 1);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn an_id_that_is_not_in_the_list_is_one_line_and_no_finding() {
        let folder = folder_with_a_door("not-in-list");
        let (exit, out, err) = call(&folder, "RQ-window");
        assert_eq!(exit, Exit::Error);
        assert_eq!(out, "");
        assert_eq!(
            err,
            "RQ-window: there is no requirement with this id in the list\n"
        );
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_requirement_with_no_receipt_names_only_its_own_finding() {
        let folder = folder_with_a_door("no-receipt");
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
    fn a_wrong_file_of_another_requirement_means_no_answer() {
        let folder = folder_with_a_door("other-broken");
        fs::write(folder.join("chips.lock/RQ-window.txt"), "not a receipt\n").unwrap();
        let (exit, out, err) = call(&folder, "RQ-one-door");
        assert_eq!(exit, Exit::Error);
        assert_eq!(out, "");
        assert!(err.starts_with("chips.lock/RQ-window.txt: "), "{err}");
        fs::remove_dir_all(&folder).unwrap();
    }
}
