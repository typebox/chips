//! The command `chips lost <before> <after>`: names each requirement and each debt of the older
//! folder `<before>` that the newer folder `<after>` does not have. Only the id counts. It does not
//! say why a thing is gone: a person must decide that, and no gate reads this answer. It opens no
//! receipt, no waiver, no approval and no signature. It reads the documents below `docs` of each
//! folder, as `chips find` reads them, and the debts, which the gates read too.
//!
//! Each folder is checked in two steps, first `<before>` and then `<after>`. The steps stop at the
//! first that goes wrong: there is then no answer. A line about a file or a folder below `docs`, or
//! about `docs` itself, gets the folder as it was typed in front of its path. A line about the
//! folder that was named stays as it is.

use chips_debts::debt_ids;
use chips_find::{Problem, Row, list};
use chips_plugin::{Exit, Plugin};
use std::collections::HashSet;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips lost <before> <after>";

/// The plugin of `chips lost`.
pub struct Lost;

impl Plugin for Lost {
    fn name(&self) -> &'static str {
        "lost"
    }

    fn summary(&self) -> &'static str {
        "Name each requirement and each debt of an older folder that a newer folder does not have"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [before, after] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        lost(Path::new(before), Path::new(after), out, err)
    }
}

/// The requirements and the debts of one folder, after its two steps went well.
struct Checked {
    /// Each requirement of the list, in the order of the bytes of the ids.
    requirements: Vec<Row>,
    /// The id of each debt, in the order of the bytes.
    debts: Vec<String>,
}

/// One requirement or debt that is gone: its id, its kind (`0` for a requirement, `1` for a debt)
/// and the line that names it. Sorted, the tuples are in the order of the id, and then
/// `requirement` comes before `debt`.
type Gone = (String, u8, String);

/// Runs the checks of one folder: its list of requirements, then its folder of debts. Each line of
/// a refusal starts with the folder as it was typed.
fn check(folder: &Path) -> Result<Checked, Vec<Vec<u8>>> {
    let requirements = match list(folder) {
        Ok(rows) => rows,
        Err(problems) => return Err(problems.iter().map(|p| shown(folder, p)).collect()),
    };
    let ids: HashSet<&str> = requirements.iter().map(|row| row.id.as_str()).collect();
    let debts = match debt_ids(folder, &ids) {
        Ok(debts) => debts,
        Err(lines) => return Err(lines.iter().map(|line| prefixed(folder, line)).collect()),
    };
    Ok(Checked {
        requirements,
        debts,
    })
}

/// The line of a problem of `find` as chips shows it: a line about the folder that was named stays
/// as it is, and a line about a file or folder below `docs`, or about `docs` itself, gets the folder
/// in front of its path.
fn shown(folder: &Path, problem: &Problem) -> Vec<u8> {
    match problem {
        Problem::Named(line) => line.as_bytes().to_vec(),
        Problem::Below(line) => prefixed(folder, line),
    }
}

/// The folder as it was typed, then `/`, then the line. When the folder ends with `/`, the line has
/// two of them, and that is as typed. The folder is bytes, because a name can be no UTF-8.
fn prefixed(folder: &Path, line: &str) -> Vec<u8> {
    let mut bytes = folder.as_os_str().as_encoded_bytes().to_vec();
    bytes.push(b'/');
    bytes.extend_from_slice(line.as_bytes());
    bytes
}

/// Compares the two folders. Each requirement and each debt of `before` that `after` does not have
/// by its id is gone. With nothing gone, standard output has the id of each requirement of
/// `before`, and the answer is yes. Otherwise standard error has one line for each gone thing.
fn lost(before: &Path, after: &Path, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
    let older = match check(before) {
        Ok(checked) => checked,
        Err(lines) => return report(err, &lines),
    };
    let newer = match check(after) {
        Ok(checked) => checked,
        Err(lines) => return report(err, &lines),
    };
    let newer_requirements: HashSet<&str> = newer
        .requirements
        .iter()
        .map(|row| row.id.as_str())
        .collect();
    let newer_debts: HashSet<&str> = newer.debts.iter().map(String::as_str).collect();
    let mut gone: Vec<Gone> = Vec::new();
    for row in &older.requirements {
        if !newer_requirements.contains(row.id.as_str()) {
            let line = format!("{}: requirement: {}", row.id, row.path);
            gone.push((row.id.clone(), 0, line));
        }
    }
    for id in &older.debts {
        if !newer_debts.contains(id.as_str()) {
            let line = format!("{id}: debt: chips.debts/{id}.txt");
            gone.push((id.clone(), 1, line));
        }
    }
    if gone.is_empty() {
        for row in &older.requirements {
            writeln!(out, "{}", row.id)?;
        }
        return Ok(Exit::Pass);
    }
    gone.sort();
    for (_, _, line) in &gone {
        writeln!(err, "{line}")?;
    }
    Ok(Exit::Fail)
}

/// Writes each line to standard error, and gives the exit of a step with no answer. The lines are
/// bytes and not the strings of `chips_plugin::report`, because the name of a folder in a line can
/// be no UTF-8.
fn report(err: &mut dyn Write, lines: &[Vec<u8>]) -> io::Result<Exit> {
    for line in lines {
        err.write_all(line)?;
        err.write_all(b"\n")?;
    }
    Ok(Exit::Error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    /// A folder for one test, below the target folder of this build. It is made empty first.
    fn test_folder(name: &str) -> PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/lost-tests");
        let folder = folder.join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// Writes the requirement `id` below the folder `docs` of `folder`, with one line of text.
    fn write_requirement(folder: &Path, id: &str) {
        let requirements = folder.join("docs/epics/house/requirements");
        fs::create_dir_all(&requirements).unwrap();
        let text = format!("---\nid: {id}\ntitle: A door\n---\nThe door opens.\n");
        fs::write(requirements.join(format!("{id}.md")), text).unwrap();
    }

    /// Runs `lost` on the two folders. It gives the exit, the standard output and the standard error.
    fn run_lost(before: &Path, after: &Path) -> (Exit, Vec<u8>, Vec<u8>) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = lost(before, after, &mut out, &mut err).unwrap();
        (exit, out, err)
    }

    #[test]
    fn a_folder_with_a_slash_at_the_end_has_two_slashes_before_a_file_line() {
        let line = prefixed(Path::new("before/"), "docs/x.md:2: a reason");
        assert_eq!(line, b"before//docs/x.md:2: a reason");
    }

    #[test]
    fn a_line_about_the_folder_stays_and_a_line_about_a_file_gets_the_folder() {
        let folder = Path::new("before");
        let about_folder = Problem::Named("before: there is no folder docs".into());
        assert_eq!(
            shown(folder, &about_folder),
            b"before: there is no folder docs"
        );
        let about_file = Problem::Below("docs/x.md: a reason".into());
        assert_eq!(shown(folder, &about_file), b"before/docs/x.md: a reason");
    }

    #[test]
    fn a_requirement_and_its_debt_that_are_gone_give_two_lines_and_the_yes_is_not_printed() {
        let before = test_folder("gone-both-before");
        let after = test_folder("gone-both-after");
        for id in ["RQ-back-door", "RQ-fire-exit"] {
            write_requirement(&before, id);
        }
        write_requirement(&after, "RQ-back-door");
        fs::create_dir_all(before.join("chips.debts")).unwrap();
        let debt = "debt: 1\nrequirement: RQ-fire-exit\nowed: a lock\ndue-date: 2027-06-30\n";
        fs::write(before.join("chips.debts/RQ-fire-exit.txt"), debt).unwrap();
        fs::create_dir_all(after.join("chips.debts")).unwrap();

        let (exit, out, err) = run_lost(&before, &after);
        assert_eq!(exit, Exit::Fail);
        assert!(out.is_empty());
        assert_eq!(
            String::from_utf8(err).unwrap(),
            "RQ-fire-exit: requirement: docs/epics/house/requirements/RQ-fire-exit.md\n\
             RQ-fire-exit: debt: chips.debts/RQ-fire-exit.txt\n"
        );
    }

    #[test]
    fn a_gone_debt_comes_before_a_gone_requirement_with_a_later_id() {
        // The requirement RQ-b is gone and the debt of RQ-a is gone. The requirement is found
        // first, so without the sort its line would come first, and the order of the ids fails.
        let before = test_folder("order-before");
        let after = test_folder("order-after");
        write_requirement(&before, "RQ-a");
        write_requirement(&before, "RQ-b");
        write_requirement(&after, "RQ-a");
        fs::create_dir_all(before.join("chips.debts")).unwrap();
        let debt = "debt: 1\nrequirement: RQ-a\nowed: a lock\ndue-date: 2027-06-30\n";
        fs::write(before.join("chips.debts/RQ-a.txt"), debt).unwrap();

        let (exit, out, err) = run_lost(&before, &after);
        assert_eq!(exit, Exit::Fail);
        assert!(out.is_empty());
        assert_eq!(
            String::from_utf8(err).unwrap(),
            "RQ-a: debt: chips.debts/RQ-a.txt\n\
             RQ-b: requirement: docs/epics/house/requirements/RQ-b.md\n"
        );
    }

    #[test]
    fn a_new_requirement_and_a_gone_one_are_still_one_gone() {
        // A count would say nothing is gone here, because both folders have one requirement.
        let before = test_folder("count-before");
        let after = test_folder("count-after");
        write_requirement(&before, "RQ-old-door");
        write_requirement(&after, "RQ-new-door");

        let (exit, out, err) = run_lost(&before, &after);
        assert_eq!(exit, Exit::Fail);
        assert!(out.is_empty());
        assert_eq!(
            String::from_utf8(err).unwrap(),
            "RQ-old-door: requirement: docs/epics/house/requirements/RQ-old-door.md\n"
        );
    }

    #[test]
    fn with_nothing_gone_standard_output_has_the_ids_in_the_order_of_the_bytes() {
        let before = test_folder("yes-before");
        let after = test_folder("yes-after");
        for folder in [&before, &after] {
            write_requirement(folder, "RQ-b-door");
            write_requirement(folder, "RQ-a-door");
        }
        let (exit, out, err) = run_lost(&before, &after);
        assert_eq!(exit, Exit::Pass);
        assert_eq!(String::from_utf8(out).unwrap(), "RQ-a-door\nRQ-b-door\n");
        assert!(err.is_empty());
    }
}
