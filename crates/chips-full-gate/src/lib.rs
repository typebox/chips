//! The command `chips full-gate <folder> <build> <signers> <today>`: the gate with waivers, and each
//! gate question of the build. It says yes only when the gate with waivers says yes and no gate
//! question has a finding. The gate questions come from the build, in the order of its list. This
//! crate knows none of them, so a build without a gate question refuses its folder.

use chips_gate::{read_inputs_from, read_signer_bytes, write_answer};
use chips_plugin::{Answer, Exit, GateQuestion, Input, Plugin, Requirement, report};
use chips_waivers::{Comparison, KNOWN_FOLDERS, check_today, compare, read_files};
use std::collections::{BTreeMap, HashSet};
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
        "Say yes when the gate with waivers says yes, and no gate question of this build has a finding"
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

/// Checks the folder of each gate question of the build. The folder is `chips.` and then one or
/// more small letters. It is not a folder of chips itself, and no other question has it. A
/// question that breaks one of these rules stops `full-gate` with an error, and chips ends with 3.
/// No other command of the build stops, because only `full-gate` asks the questions.
///
/// # Errors
///
/// An error that names the folder and the rule that it breaks.
fn check_questions(questions: &[&dyn GateQuestion]) -> io::Result<()> {
    for (i, question) in questions.iter().enumerate() {
        let name = question.folder();
        let letters = name.strip_prefix("chips.").unwrap_or_default();
        let message = if KNOWN_FOLDERS.contains(&name) {
            format!("a gate question has the folder '{name}', which is a folder of chips")
        } else if questions[..i].iter().any(|q| q.folder() == name) {
            format!("two gate questions have the folder '{name}'")
        } else if letters.is_empty() || !letters.bytes().all(|b| b.is_ascii_lowercase()) {
            format!(
                "a gate question has the folder '{name}', which is not chips. and then small letters"
            )
        } else {
            continue;
        };
        return Err(io::Error::other(message));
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
    let listed: Vec<Requirement> = files
        .rows()
        .iter()
        .map(|row| Requirement {
            id: row.id.clone(),
            sha256: row.sha256.clone(),
        })
        .collect();
    // The list of signers is read one time, and its bytes are given to the questions and then
    // parsed. When it cannot be read, the questions get no bytes, and the answer has no yes.
    let signer_bytes = read_signer_bytes(signers);
    let signer_text: &[u8] = match &signer_bytes {
        Ok(text) => text,
        Err(_) => &[],
    };
    let input = Input {
        folder,
        requirements: &listed,
        signers: signer_text,
        today,
    };
    // Each wrong file has its line: the lock, the waivers, the gate questions, the unknown folders,
    // then the build, then the list of signers.
    let mut wrong = files.problems();
    let mut asked = Vec::new();
    // Two questions can name the same wrong test, because they share the tests. Its line comes
    // from the first question that gives it, and a later one leaves it out.
    let mut given: HashSet<String> = HashSet::new();
    for question in questions {
        let mut answer = question.ask(&input);
        answer.unclear.retain(|line| !given.contains(line));
        given.extend(answer.unclear.iter().cloned());
        wrong.append(&mut answer.unclear);
        asked.push((question.folder(), answer));
    }
    let mut known: Vec<&str> = KNOWN_FOLDERS.to_vec();
    known.extend(questions.iter().map(|question| question.folder()));
    wrong.extend(unknown_names(folder, &known));
    let Some(inputs) = read_inputs_from(build, signers, signer_bytes, &mut wrong) else {
        return report(err, &wrong);
    };
    let found = compare(&files, &inputs, today)?;
    let (yes, findings) = combine(&ids, found, asked);
    write_answer(out, err, &yes, &findings)
}

/// Puts the answer of the gate with waivers and the answers of the gate questions together. It
/// gives the lines of a yes, and the lines of the findings. A line for a requirement comes after
/// the lines of the gate with waivers for it. A finding for an id that is not in the list is still a
/// finding, and its line comes after all others. A line of yes for an id that is not in the list is
/// a finding too, because the question names a requirement that is not there.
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
    // The ids of the list come first, then the others, and each group is in the order of the bytes
    // of the ids. The sort is stable, so the lines of one id keep the order in which they were added.
    findings.sort_by(|a, b| {
        (!ids.contains(a.0.as_str()))
            .cmp(&!ids.contains(b.0.as_str()))
            .then_with(|| a.0.cmp(&b.0))
    });
    // Each line of yes is for an id of the list, so the order of the ids is enough.
    yes.sort_by(|a, b| a.0.cmp(&b.0));
    let findings = findings.into_iter().map(|(_, line)| line).collect();
    let yes = yes
        .into_iter()
        .map(|(id, text)| format!("{id}  {text}"))
        .collect();
    (yes, findings)
}

/// Whether `name` is `chips.` and then one or more letters. Capitals count as small letters, also
/// in `chips.`, so `Chips.Approvals` has this form.
fn is_chips_name(name: &str) -> bool {
    let Some(letters) = name.get(6..) else {
        return false;
    };
    name.get(..6)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("chips."))
        && !letters.is_empty()
        && letters.bytes().all(|b| b.is_ascii_alphabetic())
}

/// The lines for each folder or link in `folder` whose name is of the form of [`is_chips_name`],
/// when `known` does not have it. A name that differs from a known one only in capitals is known,
/// and it gets no line here, because the rules of that folder give one. A regular file is no
/// folder, so it gets no line. The lines are in the order of the bytes of the names.
fn unknown_names(folder: &Path, known: &[&str]) -> Vec<String> {
    let listing = match fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(e) => return vec![format!("{}: cannot read the folder: {e}", folder.display())],
    };
    let mut errors = Vec::new();
    let mut unknown = BTreeMap::new();
    for entry in listing {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                errors.push(format!("{}: cannot read a name: {e}", folder.display()));
                continue;
            }
        };
        // A name of this form has only ASCII letters, so a name that is not UTF-8 is no such name.
        let name = entry.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        if !is_chips_name(text) || known.iter().any(|k| k.eq_ignore_ascii_case(text)) {
            continue;
        }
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
            Err(e) => format!("{text}: cannot read: {e}"),
        };
        unknown.insert(text.to_string(), line);
    }
    errors.into_iter().chain(unknown.into_values()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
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

    /// A gate question for the tests. It has a folder, and it gives back the answer that it holds.
    struct Fake(&'static str, Answer);

    impl GateQuestion for Fake {
        fn folder(&self) -> &'static str {
            self.0
        }

        fn ask(&self, _: &Input<'_>) -> Answer {
            self.1.clone()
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

    /// Runs `chips full-gate` on the folder `name` with these questions. It gives the exit, the
    /// standard output and the standard error.
    fn run_with(name: &str, questions: &[&dyn GateQuestion]) -> (Exit, String, String) {
        let folder = one_requirement(name);
        let plugin = FullGate { questions };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = plugin
            .run(&words(&folder, "2027-03-01"), &mut out, &mut err)
            .unwrap();
        fs::remove_dir_all(&folder).unwrap();
        let text = |b| String::from_utf8(b).unwrap();
        (exit, text(out), text(err))
    }

    #[test]
    fn with_no_gate_question_a_requirement_with_no_receipt_is_a_no() {
        let none: [&dyn GateQuestion; 0] = [];
        let (exit, out, err) = run_with("no-questions", &none);
        assert_eq!(exit, Exit::Fail);
        assert_eq!(out, "");
        assert_eq!(
            err,
            "RQ-one-door: receipt: there is no receipt in the lock\n"
        );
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

    /// A gate question that says what it got: the fingerprint of its first requirement, and the
    /// bytes of the list of signers. Each is a finding, so the full gate shows them.
    struct Echo;

    impl GateQuestion for Echo {
        fn folder(&self) -> &'static str {
            "chips.echo"
        }

        fn ask(&self, input: &Input<'_>) -> Answer {
            let first = &input.requirements[0];
            let text = format!(
                "echo: {} {:?}",
                first.sha256,
                String::from_utf8_lossy(input.signers)
            );
            Answer {
                findings: vec![line(&first.id, &text)],
                ..Answer::default()
            }
        }
    }

    #[test]
    fn a_gate_question_gets_the_fingerprint_and_the_bytes_that_the_gate_read() {
        // A list with one signer, so that the bytes are not empty: a question that got nothing
        // would give another text. The list is a valid list of the form chips reads.
        const LIST: &str = "ana ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIEpeMJGK9sAjTSzJU2pY6Dp0TfHZvS5RLJ2ppK2QTAtN laptop\n";
        let folder = one_requirement("echo-input");
        fs::write(folder.join("signers"), LIST).unwrap();
        let questions: [&dyn GateQuestion; 1] = [&Echo];
        let plugin = FullGate {
            questions: &questions,
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = plugin
            .run(&words(&folder, "2027-03-01"), &mut out, &mut err)
            .unwrap();
        fs::remove_dir_all(&folder).unwrap();
        // The fingerprint is that of the text of `one_requirement`, as `sha256sum` gives it.
        let expected = format!(
            "RQ-one-door: receipt: there is no receipt in the lock\n\
             RQ-one-door: echo: 8e1087ecc43a6455d2d25fa10c5c38310348984a37a0941da2b66cabb1cef2d2 {LIST:?}\n"
        );
        assert_eq!(exit, Exit::Fail);
        assert_eq!(String::from_utf8(err).unwrap(), expected);
    }

    #[test]
    fn a_finding_for_an_id_that_is_not_in_the_list_gives_a_no_and_its_line_on_stderr() {
        // The requirement has no receipt, so the gate itself says no. The question adds a line
        // for an id that is not in the list, and that line comes after the line of the gate.
        let question = Fake(
            "chips.test",
            Answer {
                findings: vec![line("RQ-gone", "x: y")],
                ..Answer::default()
            },
        );
        let (exit, out, err) = run_with("finding-not-listed", &[&question]);
        assert_eq!(exit, Exit::Fail);
        assert_eq!(out, "");
        assert_eq!(
            err,
            "RQ-one-door: receipt: there is no receipt in the lock\nRQ-gone: x: y\n"
        );
    }

    #[test]
    fn the_lines_of_two_gate_questions_come_in_the_order_of_the_list() {
        let first = Fake(
            "chips.first",
            Answer {
                findings: vec![line("RQ-one-door", "first finding")],
                ..Answer::default()
            },
        );
        let second = Fake(
            "chips.second",
            Answer {
                findings: vec![line("RQ-one-door", "second finding")],
                ..Answer::default()
            },
        );
        let (_, _, err) = run_with("two-questions", &[&first, &second]);
        assert_eq!(
            err,
            "RQ-one-door: receipt: there is no receipt in the lock\n\
             RQ-one-door: first finding\n\
             RQ-one-door: second finding\n"
        );
    }

    #[test]
    fn the_yes_lines_of_two_gate_questions_come_in_the_order_of_the_list() {
        let found = all_yes(&[("RQ-a", "ana")]);
        let first = Answer {
            yes: vec![line("RQ-a", "first")],
            ..Answer::default()
        };
        let second = Answer {
            yes: vec![line("RQ-a", "second")],
            ..Answer::default()
        };
        let asked = vec![("chips.first", first), ("chips.second", second)];
        let (yes, findings) = combine(&ids(&["RQ-a"]), found, asked);
        assert_eq!(yes, ["RQ-a  ana", "RQ-a  first", "RQ-a  second"]);
        assert!(findings.is_empty());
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
    fn a_wrong_test_that_two_questions_name_has_one_line() {
        // The approvals and the files by hand both read the tests, so both name the same wrong
        // test. The line comes once, and the other line of the second question stays.
        let test = "features/z.feature:7: the tag is wrong".to_string();
        let first = Fake(
            "chips.first",
            Answer {
                unclear: vec![test.clone()],
                ..Answer::default()
            },
        );
        let second = Fake(
            "chips.second",
            Answer {
                unclear: vec![test.clone(), "chips.second/x: not a file".into()],
                ..Answer::default()
            },
        );
        let (exit, out, err) = run_with("unclear-twice", &[&first, &second]);
        assert_eq!(exit, Exit::Error);
        assert_eq!(out, "");
        assert_eq!(err, format!("{test}\nchips.second/x: not a file\n"));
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

    /// The error of `full-gate` for these questions. It must be an error, and no output may come.
    fn refusal(name: &str, questions: &[&dyn GateQuestion]) -> String {
        let folder = one_requirement(name);
        let plugin = FullGate { questions };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let error = plugin
            .run(&words(&folder, "2027-03-01"), &mut out, &mut err)
            .unwrap_err();
        assert!(out.is_empty() && err.is_empty());
        fs::remove_dir_all(&folder).unwrap();
        error.to_string()
    }

    #[test]
    fn a_gate_question_with_the_folder_of_chips_is_refused() {
        let bad = Fake("chips.lock", Answer::default());
        let message = refusal("refused-chips", &[&bad]);
        assert!(message.contains("which is a folder of chips"), "{message}");
    }

    #[test]
    fn two_gate_questions_with_one_folder_are_refused() {
        let (a, b) = (
            Fake("chips.debts", Answer::default()),
            Fake("chips.debts", Answer::default()),
        );
        let message = refusal("refused-two", &[&a, &b]);
        assert!(
            message.contains("two gate questions have the folder 'chips.debts'"),
            "{message}"
        );
    }

    #[test]
    fn a_folder_with_nothing_after_the_dot_is_refused() {
        let bad = Fake("chips.", Answer::default());
        let message = refusal("refused-empty", &[&bad]);
        assert!(
            message.contains("not chips. and then small letters"),
            "{message}"
        );
    }

    #[test]
    fn a_folder_with_a_capital_is_refused() {
        let bad = Fake("chips.Debts", Answer::default());
        let message = refusal("refused-capital", &[&bad]);
        assert!(
            message.contains("not chips. and then small letters"),
            "{message}"
        );
    }
}
