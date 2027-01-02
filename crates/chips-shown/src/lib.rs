//! The command `chips shown <folder>`: for each requirement, its tests and its file by hand. A test
//! is a scenario, function or method whose tag or marker names the requirement. A file by hand is
//! `chips.byhand/<id>.txt`, which a person wrote. A requirement with neither is named, and chips
//! ends with 1. chips reads the requirements, the tags and the files by hand. It runs no test and
//! reads no receipt.
//!
//! The tests come from [`chips_approvals::read_listings`], which runs the second part of each
//! command that finds tests. So the lines are those of `chips tests`, `chips rust-tests`,
//! `chips dotnet-tests` and `chips python-tests`.

use chips_approvals::read_listings;
use chips_core::{BY_HAND_MAX, Refusal, read_by_hand};
use chips_lock::{Kind, read_folder};
use chips_plugin::{Exit, Plugin, report};
use chips_tests::Finder;
use std::collections::{BTreeMap, HashSet};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips shown <folder>";

/// The kind of the folder `chips.byhand`: one file by hand for each requirement, with no signature.
const BY_HAND: Kind<ByHandValues> = Kind {
    name: "chips.byhand",
    noun: "file by hand",
    words: "the folder of the files by hand",
    max: BY_HAND_MAX,
    signed: false,
    read: read_by_hand_values,
};

/// The values of a file by hand, as the command prints them.
struct ByHandValues {
    /// How a person shows the requirement, in the words of the file.
    how: String,
}

/// The values of a file by hand, read from its bytes. The file must be for the requirement `id`.
fn read_by_hand_values(text: &[u8], id: &str) -> Result<ByHandValues, Refusal> {
    let file = read_by_hand(text)?;
    if file.requirement != id.as_bytes() {
        return Err(Refusal::Document("the file is for another requirement"));
    }
    Ok(ByHandValues {
        how: String::from_utf8_lossy(file.how).into_owned(),
    })
}

/// The plugin of `chips shown`. It holds the finders of the build, which are the second parts of
/// the commands that find tests.
pub struct Shown<'a> {
    /// The second parts of the commands that find tests, in the order of the build.
    pub finders: &'a [Finder],
}

impl Plugin for Shown<'_> {
    fn name(&self) -> &'static str {
        "shown"
    }

    fn summary(&self) -> &'static str {
        "Print how each requirement is shown, by a test or by a file by hand. A requirement with neither ends the command with 1"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [folder] = args else {
            writeln!(err, "chips: usage: {USAGE}")?;
            return Ok(Exit::Usage);
        };
        let folder = Path::new(folder);
        // The list of day 9 comes first. When it has no list, its messages are the only ones.
        let rows = match chips_find::find(folder) {
            Ok(rows) => rows,
            Err(lines) => return report(err, &lines),
        };
        let ids: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
        // The tests come second, then the files by hand. Each step stops the command before the
        // next.
        let listings = match read_listings(folder, &ids, self.finders) {
            Ok(listings) => listings,
            Err(lines) => return report(err, &lines),
        };
        let by_hand = read_folder(folder, &BY_HAND, &ids);
        if !by_hand.problems.is_empty() {
            let lines: Vec<String> = by_hand.problems.into_iter().map(|(_, line)| line).collect();
            return report(err, &lines);
        }
        // The lines of the tests of each requirement. Each requirement gets its tests in the order
        // of the finders, and each list keeps the order of its tests. The map is only read by id,
        // so the order of the requirements comes from the loop over `rows`, not from the map.
        let mut test_lines: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for listing in &listings {
            for requirement in &listing.requirements {
                for test in &requirement.tests {
                    test_lines
                        .entry(requirement.id.as_str())
                        .or_default()
                        .push(format!("{}  {}:{}", requirement.id, test.path, test.line));
                }
            }
        }
        // `rows` is in the order of the bytes of the ids, and each id is there one time. Nothing is
        // printed until each requirement is known, so a no leaves standard output empty.
        let (mut shown, mut neither) = (Vec::new(), Vec::new());
        for row in &rows {
            let id = row.id.as_str();
            let hand = by_hand.docs.get(id);
            if !test_lines.contains_key(id) && hand.is_none() {
                neither.push(format!(
                    "{id}: shown: no test has its tag, and no file in chips.byhand says how to show it"
                ));
                continue;
            }
            shown.extend(test_lines.get(id).into_iter().flatten().cloned());
            if let Some(stored) = hand {
                shown.push(format!("{id}  by hand: {}", stored.values.how));
            }
        }
        if !neither.is_empty() {
            for line in &neither {
                writeln!(err, "{line}")?;
            }
            return Ok(Exit::Fail);
        }
        for line in &shown {
            writeln!(out, "{line}")?;
        }
        Ok(Exit::Pass)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_by_hand_for_another_requirement_is_refused_with_no_line_number() {
        let text = b"by-hand: 1\nrequirement: RQ-back-door\nhow: the back door is checked\n";
        assert!(matches!(
            read_by_hand_values(text, "RQ-one-door"),
            Err(Refusal::Document("the file is for another requirement"))
        ));
    }

    #[test]
    fn the_words_of_how_are_kept_as_they_are() {
        let text =
            b"by-hand: 1\nrequirement: RQ-exit-sign\nhow: Mia reads the sign on the first Monday\n";
        let values = read_by_hand_values(text, "RQ-exit-sign").ok().unwrap();
        assert_eq!(values.how, "Mia reads the sign on the first Monday");
    }

    #[test]
    fn a_command_line_with_no_folder_is_a_usage_error_with_the_usage_on_stderr() {
        let shown = Shown { finders: &[] };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = shown.run(&[], &mut out, &mut err).unwrap();
        assert_eq!(exit, Exit::Usage);
        assert!(out.is_empty());
        assert_eq!(
            String::from_utf8(err).unwrap(),
            "chips: usage: chips shown <folder>\n"
        );
    }

    #[test]
    fn a_requirement_with_a_test_and_a_file_by_hand_is_not_named_and_the_one_with_neither_is() {
        // RQ-exit-sign has a test and a file by hand, and RQ-back-door has neither.
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/shown-tests/test-and-file-and-neither");
        let _ = std::fs::remove_dir_all(&folder);
        let files = [
            (
                "docs/epics/house/requirements/RQ-exit-sign.md",
                "---\nid: RQ-exit-sign\ntitle: The Exit Sign\n---\nThe sign at the fire exit is lit.\n",
            ),
            (
                "docs/epics/house/requirements/RQ-back-door.md",
                "---\nid: RQ-back-door\ntitle: The Back Door\n---\nThe back door has a lock.\n",
            ),
            (
                "features/house.feature",
                "Feature: The house\n\n  @RQ-exit-sign\n  Scenario: Test 0\n    Given a door\n",
            ),
            (
                "chips.byhand/RQ-exit-sign.txt",
                "by-hand: 1\nrequirement: RQ-exit-sign\nhow: Mia reads the sign on the first Monday\n",
            ),
        ];
        for (rel, text) in files {
            let path = folder.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let shown = Shown {
            finders: &[chips_tests::tests_for],
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = shown
            .run(&[folder.into_os_string()], &mut out, &mut err)
            .unwrap();
        assert_eq!(exit, Exit::Fail);
        assert!(out.is_empty());
        assert_eq!(
            String::from_utf8(err).unwrap(),
            "RQ-back-door: shown: no test has its tag, and no file in chips.byhand says how to show it\n"
        );
    }

    #[test]
    fn help_shows_the_usage_on_stdout() {
        let shown = Shown { finders: &[] };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = shown.run(&["--help".into()], &mut out, &mut err).unwrap();
        assert_eq!(exit, Exit::Pass);
        assert!(
            String::from_utf8(out)
                .unwrap()
                .starts_with("Usage: chips shown <folder>\n")
        );
        assert!(err.is_empty());
    }
}
