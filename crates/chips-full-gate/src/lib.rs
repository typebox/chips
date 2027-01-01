//! The command `chips full-gate <folder> <build> <signers> <today>`: the gate with waivers, and each
//! gate question of the build. It says yes only when the gate with waivers says yes and no gate
//! question has a finding. The gate questions come from the build, in the order of its list. This
//! crate knows none of them, so a build without a gate question refuses its folder.

use chips_core::is_date;
use chips_gate::{read_inputs, write_answer};
use chips_plugin::{Answer, Exit, GateQuestion, Plugin, report};
use chips_waivers::{Comparison, compare, read_files};
use std::cmp::Ordering;
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips full-gate <folder> <build> <signers> <today>";

/// The plugin of `chips full-gate`. It holds the gate questions of the build.
pub struct FullGate<'a> {
    /// The gate questions of the build, in the order of its list.
    pub questions: &'a [&'a dyn GateQuestion],
}

impl Plugin for FullGate<'_> {
    fn name(&self) -> &'static str {
        "full-gate"
    }

    fn summary(&self) -> &'static str {
        "Say yes when the gate with waivers says yes, and no debt is past its due date"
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
        check_questions(self.questions)?;
        gate(
            Path::new(folder),
            Path::new(build),
            Path::new(signers),
            today.as_encoded_bytes(),
            self.questions,
            out,
            err,
        )
    }
}

/// Checks the folder of each gate question of the build. The name is `chips.` and then one or more
/// small letters, and the name of a folder that chips knows is not allowed. No two questions have
/// one name. A build that breaks these rules is wrong, so chips stops with an error, as it does for
/// two plugins with one name.
///
/// # Errors
///
/// An error that names the folder of the question that breaks a rule.
fn check_questions(questions: &[&dyn GateQuestion]) -> io::Result<()> {
    for (i, question) in questions.iter().enumerate() {
        let name = question.folder();
        let known = name == "chips.lock" || name == "chips.waivers";
        let small = name.strip_prefix("chips.").is_some_and(|letters| {
            !letters.is_empty() && letters.bytes().all(|b| b.is_ascii_lowercase())
        });
        let again = questions[..i].iter().any(|q| q.folder() == name);
        if known || !small || again {
            let message = format!("this build has a gate question with a wrong folder: '{name}'");
            return Err(io::Error::other(message));
        }
    }
    Ok(())
}

/// Gives the answer of the full gate. The requirements come first, as `chips find` reads them, and
/// when it has no list, its messages are the only ones. Then the lock, the waivers, the gate
/// questions, the folders that this build does not know, the build and the list of signers are
/// read. When one of them is wrong there is no answer. Otherwise the gate with waivers and the
/// gate questions give their lines, and the answer is yes only when there is no finding.
fn gate(
    folder: &Path,
    build: &Path,
    signers: &Path,
    today: &[u8],
    questions: &[&dyn GateQuestion],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    let files = match read_files(folder) {
        Ok(files) => files,
        Err(lines) => return report(err, &lines),
    };
    let ids = files.ids();
    // Each wrong file has its line: the lock, the waivers, the gate questions, the unknown folders,
    // then the build, then the list of signers.
    let mut wrong = files.problems();
    let mut asked = Vec::new();
    for question in questions {
        let mut answer = question.ask(folder, &ids, today);
        wrong.append(&mut answer.unclear);
        asked.push((question.folder(), answer));
    }
    let mut known = vec!["chips.lock", "chips.waivers"];
    known.extend(questions.iter().map(|question| question.folder()));
    wrong.extend(unknown_names(folder, &known));
    let Some(inputs) = read_inputs(build, signers, &mut wrong) else {
        return report(err, &wrong);
    };
    let found = compare(&files, &inputs, today)?;
    let (yes, findings) = combine(&ids, found, asked);
    write_answer(out, err, &yes, &findings)
}

/// Puts the answer of the gate with waivers and the answers of the gate questions together. It
/// gives the lines of a yes, and the lines of the findings. A line for a requirement comes after
/// the lines of the gate with waivers for it, and the lines for the ids of the list come in the
/// order of their bytes. A finding for an id that is not in the list is still a finding, and its
/// line comes after all others. A line of yes for an id that is not in the list is a finding too,
/// because the question names a requirement that is not there.
fn combine(
    ids: &HashSet<&str>,
    found: Comparison,
    asked: Vec<(&str, Answer)>,
) -> (Vec<String>, Vec<String>) {
    let mut findings: Vec<(String, String)> = found
        .findings
        .iter()
        .map(|finding| (finding.id.clone(), finding.line()))
        .collect();
    let mut yes = found.yes;
    for (name, answer) in asked {
        for line in answer.findings {
            let text = format!("{}: {}", line.id, line.text);
            findings.push((line.id, text));
        }
        for line in answer.yes {
            if ids.contains(line.id.as_str()) {
                yes.push((line.id, line.text));
            } else {
                let text = format!(
                    "{}: {name}: the gate question gives a yes for a requirement that is not in the list",
                    line.id
                );
                findings.push((line.id, text));
            }
        }
    }
    // A sort that is stable keeps the lines of one id in the order in which they were added.
    findings.sort_by(|a, b| by_id(ids, &a.0, &b.0));
    yes.sort_by(|a, b| by_id(ids, &a.0, &b.0));
    let findings = findings.into_iter().map(|(_, line)| line).collect();
    let yes = yes
        .into_iter()
        .map(|(id, text)| format!("{id}  {text}"))
        .collect();
    (yes, findings)
}

/// Orders two ids: the ids of the list first, and then the others. Each group is in the order of
/// the bytes of the ids.
fn by_id(ids: &HashSet<&str>, a: &str, b: &str) -> Ordering {
    (!ids.contains(a))
        .cmp(&!ids.contains(b))
        .then_with(|| a.cmp(b))
}

/// Whether `name` is `chips.` and then one or more letters, in small letters or in capitals. The
/// prefix is also in capitals when it is: `Chips.Approvals` is a name of this form.
fn is_chips_name(name: &[u8]) -> bool {
    let Some(letters) = name.get(6..) else {
        return false;
    };
    name[..6].eq_ignore_ascii_case(b"chips.")
        && !letters.is_empty()
        && letters.iter().all(u8::is_ascii_alphabetic)
}

/// The lines for each folder or link in `folder` whose name has the form of [`is_chips_name`], when
/// `known` does not have the name in small letters. A name that a known folder has in capitals gets
/// no line here, because the rules of that folder give one. A regular file is no folder, so it gets
/// no line. The lines are in the order of the bytes of the names.
fn unknown_names(folder: &Path, known: &[&str]) -> Vec<String> {
    let listing = match fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(e) => return vec![format!("{}: cannot read the folder: {e}", folder.display())],
    };
    let mut lines: Vec<(Vec<u8>, String)> = Vec::new();
    for entry in listing {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                let line = format!("{}: cannot read a name: {e}", folder.display());
                lines.push((Vec::new(), line));
                continue;
            }
        };
        let name = entry.file_name();
        let bytes = name.as_encoded_bytes();
        if !is_chips_name(bytes) {
            continue;
        }
        let small = bytes.to_ascii_lowercase();
        if known.iter().any(|k| k.as_bytes() == small.as_slice()) {
            continue;
        }
        let text = name.to_string_lossy().into_owned();
        let line = match entry.file_type() {
            Ok(kind) if kind.is_symlink() => {
                format!(
                    "{text}: this build does not know this name, and chips does not follow a link"
                )
            }
            Ok(kind) if kind.is_dir() => {
                format!("{text}: this build does not know this folder, so chips cannot check it")
            }
            Ok(_) => continue,
            Err(e) => format!("{text}: cannot read the name: {e}"),
        };
        lines.push((bytes.to_vec(), line));
    }
    lines.sort();
    lines.into_iter().map(|(_, line)| line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chips_gate::Finding;
    use chips_plugin::Line;
    use std::fs;
    use std::path::PathBuf;

    /// A folder for one test, below the target folder of this build. It is made empty first.
    fn test_folder(name: &str) -> PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/full-gate-tests");
        let folder = folder.join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// The ids of the list, for the tests of the combination.
    fn ids(list: &[&'static str]) -> HashSet<&'static str> {
        list.iter().copied().collect()
    }

    /// The answer of the gate with waivers for the list, with each line of a yes and no finding.
    fn all_yes(list: &[(&str, &str)]) -> Comparison {
        Comparison {
            yes: list
                .iter()
                .map(|(id, name)| (id.to_string(), name.to_string()))
                .collect(),
            findings: Vec::new(),
        }
    }

    fn line(id: &str, text: &str) -> Line {
        Line {
            id: id.into(),
            text: text.into(),
        }
    }

    /// A folder with one requirement, `RQ-one-door`, which has no receipt. Its build and its list
    /// of signers are files of their own, and the list of signers has no one in it.
    fn one_requirement(name: &str) -> PathBuf {
        let folder = test_folder(name);
        let requirements = folder.join("docs/epics/house/requirements");
        fs::create_dir_all(&requirements).unwrap();
        let text = "---\nid: RQ-one-door\ntitle: One door\n---\nThe door opens.\n";
        fs::write(requirements.join("RQ-one-door.md"), text).unwrap();
        fs::write(folder.join("build"), b"program").unwrap();
        fs::write(folder.join("signers"), b"").unwrap();
        folder
    }

    /// The four words of `chips full-gate` for `folder`, with the date `today`.
    fn words(folder: &Path, today: &str) -> Vec<OsString> {
        vec![
            folder.as_os_str().to_owned(),
            folder.join("build").into_os_string(),
            folder.join("signers").into_os_string(),
            OsString::from(today),
        ]
    }

    #[test]
    fn with_no_gate_question_a_requirement_with_no_receipt_is_a_no() {
        let folder = one_requirement("no-questions");
        let none: [&dyn GateQuestion; 0] = [];
        let plugin = FullGate { questions: &none };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = plugin
            .run(&words(&folder, "2027-03-01"), &mut out, &mut err)
            .unwrap();
        assert_eq!(exit, Exit::Fail);
        assert!(out.is_empty());
        let err = String::from_utf8(err).unwrap();
        assert_eq!(
            err,
            "RQ-one-door: receipt: there is no receipt in the lock\n"
        );
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn with_no_gate_question_a_folder_of_debts_is_refused_and_says_nothing_on_stdout() {
        let folder = one_requirement("no-questions-debts");
        fs::create_dir(folder.join("chips.debts")).unwrap();
        let none: [&dyn GateQuestion; 0] = [];
        let plugin = FullGate { questions: &none };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = plugin
            .run(&words(&folder, "2027-03-01"), &mut out, &mut err)
            .unwrap();
        assert_eq!(exit, Exit::Error);
        assert!(out.is_empty());
        let err = String::from_utf8(err).unwrap();
        assert!(
            err.starts_with("chips.debts: this build does not know this folder"),
            "{err:?}"
        );
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn with_no_gate_question_the_answer_is_that_of_the_gate_with_waivers() {
        let found = all_yes(&[("RQ-a", "ana"), ("RQ-b", "ben")]);
        let (yes, findings) = combine(&ids(&["RQ-a", "RQ-b"]), found, Vec::new());
        assert_eq!(yes, ["RQ-a  ana", "RQ-b  ben"]);
        assert!(findings.is_empty());
    }

    #[test]
    fn a_finding_for_an_id_that_is_not_in_the_list_still_gives_a_no() {
        // The gate with waivers says yes for the one requirement, but the question has a finding
        // for an id that is not in the list, so the answer has a finding and is a no.
        let found = all_yes(&[("RQ-a", "ana")]);
        let question = Answer {
            findings: vec![line("RQ-gone", "debt: due on 2027-06-30: the rest")],
            ..Answer::default()
        };
        let (_, findings) = combine(&ids(&["RQ-a"]), found, vec![("chips.test", question)]);
        assert_eq!(findings, ["RQ-gone: debt: due on 2027-06-30: the rest"]);
    }

    #[test]
    fn the_finding_for_an_id_that_is_not_in_the_list_comes_after_the_others() {
        let found = Comparison {
            yes: Vec::new(),
            findings: vec![Finding {
                id: "RQ-a".into(),
                word: "receipt",
                reason: "there is no receipt in the lock".into(),
            }],
        };
        let question = Answer {
            findings: vec![line("RQ-gone", "x: y")],
            ..Answer::default()
        };
        let (_, findings) = combine(&ids(&["RQ-a"]), found, vec![("chips.test", question)]);
        assert_eq!(
            findings,
            [
                "RQ-a: receipt: there is no receipt in the lock",
                "RQ-gone: x: y",
            ]
        );
    }

    #[test]
    fn a_line_of_a_question_comes_right_after_the_line_of_its_requirement() {
        let found = all_yes(&[("RQ-a", "ana"), ("RQ-b", "ben")]);
        let question = Answer {
            yes: vec![line("RQ-a", "debt until 2027-06-30: the rest")],
            ..Answer::default()
        };
        let (yes, findings) = combine(
            &ids(&["RQ-a", "RQ-b"]),
            found,
            vec![("chips.debts", question)],
        );
        assert_eq!(
            yes,
            [
                "RQ-a  ana",
                "RQ-a  debt until 2027-06-30: the rest",
                "RQ-b  ben",
            ]
        );
        assert!(findings.is_empty());
    }

    #[test]
    fn a_line_of_yes_for_an_id_that_is_not_in_the_list_is_a_no() {
        let found = all_yes(&[("RQ-a", "ana")]);
        let question = Answer {
            yes: vec![line("RQ-gone", "debt until 2027-06-30: the rest")],
            ..Answer::default()
        };
        let (_, findings) = combine(&ids(&["RQ-a"]), found, vec![("chips.debts", question)]);
        assert_eq!(
            findings,
            [
                "RQ-gone: chips.debts: the gate question gives a yes for a requirement that is not in the list"
            ]
        );
    }

    #[test]
    fn a_folder_that_the_build_does_not_know_is_a_line_and_a_file_is_not() {
        let folder = test_folder("unknown");
        fs::create_dir(folder.join("chips.approvals")).unwrap();
        fs::write(folder.join("chips.exe"), b"program").unwrap();
        fs::create_dir(folder.join("chips.debts")).unwrap();
        // The build knows the lock and the waivers. It does not know the debts, or the approvals.
        let known = ["chips.lock", "chips.waivers"];
        let lines = unknown_names(&folder, &known);
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines[0].starts_with("chips.approvals: "), "{lines:?}");
        assert!(lines[1].starts_with("chips.debts: "), "{lines:?}");
        // With the debts known, only the approvals have a line. The file chips.exe has none.
        let known = ["chips.lock", "chips.waivers", "chips.debts"];
        let lines = unknown_names(&folder, &known);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].starts_with("chips.approvals: "), "{lines:?}");
        fs::remove_dir_all(&folder).unwrap();
    }

    /// A gate question that has a folder name that a build must not have.
    struct BadName(&'static str);

    impl GateQuestion for BadName {
        fn folder(&self) -> &'static str {
            self.0
        }

        fn ask(&self, _: &Path, _: &HashSet<&str>, _: &[u8]) -> Answer {
            Answer::default()
        }
    }

    #[test]
    fn a_gate_question_with_a_capital_in_its_folder_stops_the_build() {
        let bad = BadName("chips.Debts");
        let questions: [&dyn GateQuestion; 1] = [&bad];
        let plugin = FullGate {
            questions: &questions,
        };
        let args: Vec<OsString> = ["f", "b", "s", "2027-06-30"].map(OsString::from).into();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert!(plugin.run(&args, &mut out, &mut err).is_err());
        assert!(out.is_empty());
    }
}
