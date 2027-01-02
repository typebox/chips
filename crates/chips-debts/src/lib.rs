//! The first gate question of the full gate: the folder `chips.debts`. A debt says what the team
//! still owes for a requirement, and when it is due. On the day after the due date, the debt is a
//! finding, and the full gate says no. The question has no command of its own.

use chips_core::{DEBT_MAX, Refusal, is_past, read_debt};
use chips_lock::{Kind, read_folder};
use chips_plugin::{Answer, GateQuestion, Input, Line};
use std::collections::HashSet;
use std::path::Path;

/// The gate question of the folder `chips.debts`.
pub struct Debts;

/// The values of a debt of the folder, as the question compares them.
struct DebtValues {
    /// What is owed, in the words of the person who wrote the debt.
    owed: String,
    /// The due date, as `YYYY-MM-DD`.
    due_date: String,
}

/// The kind of the folder `chips.debts`: one debt for each requirement, with no signatures.
const DEBTS: Kind<DebtValues> = Kind {
    name: "chips.debts",
    noun: "debt",
    words: "the debts folder",
    max: DEBT_MAX,
    signed: false,
    read: read_debt_values,
};

impl GateQuestion for Debts {
    fn folder(&self) -> &'static str {
        DEBTS.name
    }

    /// Reads each debt of the folder, then asks whether its due date is past. A debt that is past
    /// is a finding. Any other debt is a line of a yes, which the full gate shows only when the
    /// answer is yes.
    fn ask(&self, input: &Input<'_>) -> Answer {
        let ids: HashSet<&str> = input.requirements.iter().map(|r| r.id.as_str()).collect();
        let debts = read_folder(input.folder, &DEBTS, &ids);
        let unclear = debts.problems.into_iter().map(|(_, line)| line).collect();
        let (mut findings, mut yes) = (Vec::new(), Vec::new());
        for (id, stored) in debts.docs {
            let debt = stored.values;
            if is_past(debt.due_date.as_bytes(), input.today) {
                let text = format!("debt: due on {}: {}", debt.due_date, debt.owed);
                findings.push(Line { id, text });
            } else {
                let text = format!("debt until {}: {}", debt.due_date, debt.owed);
                yes.push(Line { id, text });
            }
        }
        Answer {
            unclear,
            findings,
            yes,
        }
    }
}

/// The ids of the debts of `folder`, in the order of the bytes, when the question refuses none of
/// its things. `ids` holds the ids of the requirements of the list. Otherwise it gives the lines
/// that the full gate writes for what it refuses. A refused thing is a file in the folder, or the
/// folder `chips.debts` itself, for example when it is a file. Each line starts with its path.
///
/// A debt whose due date is past is not a refusal: the full gate says no for it, but it does not
/// refuse it. So the answer is the same on every date.
///
/// # Errors
///
/// The lines for standard error, when a file of the folder is refused.
pub fn debt_ids(folder: &Path, ids: &HashSet<&str>) -> Result<Vec<String>, Vec<String>> {
    let debts = read_folder(folder, &DEBTS, ids);
    if !debts.problems.is_empty() {
        return Err(debts.problems.into_iter().map(|(_, line)| line).collect());
    }
    Ok(debts.docs.into_keys().collect())
}

/// The values of a debt, read from its bytes. The debt must be for the requirement `id`.
fn read_debt_values(text: &[u8], id: &str) -> Result<DebtValues, Refusal> {
    let debt = read_debt(text)?;
    if debt.requirement != id.as_bytes() {
        return Err(Refusal::Document("the debt is for another requirement"));
    }
    Ok(DebtValues {
        owed: String::from_utf8_lossy(debt.owed).into_owned(),
        due_date: String::from_utf8_lossy(debt.due_date).into_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chips_plugin::Requirement;
    use std::fs;
    use std::path::Path;

    /// A folder for one test, below the target folder of this build. It is made empty first.
    fn test_folder(name: &str) -> std::path::PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/debt-tests");
        let folder = folder.join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("chips.debts")).unwrap();
        folder
    }

    /// The answer of the debts of `folder` for the requirements `ids`, on the day `today`.
    fn ask(folder: &Path, ids: &HashSet<&str>, today: &[u8]) -> Answer {
        let requirements: Vec<Requirement> = ids
            .iter()
            .map(|id| Requirement {
                id: id.to_string(),
                sha256: String::new(),
            })
            .collect();
        Debts.ask(&Input {
            folder,
            requirements: &requirements,
            signers: &[],
            today,
        })
    }

    /// A debt for `RQ-one-door` that is due on 2027-06-30.
    const DEBT: &[u8] = b"debt: 1\nrequirement: RQ-one-door\nowed: the door also opens from the \
        outside\ndue-date: 2027-06-30\n";

    #[test]
    fn a_debt_is_a_line_of_yes_until_its_due_date_and_a_finding_after_it() {
        let folder = test_folder("due-date");
        fs::write(folder.join("chips.debts/RQ-one-door.txt"), DEBT).unwrap();
        let ids: HashSet<&str> = ["RQ-one-door"].into();
        let on_the_day = ask(&folder, &ids, b"2027-06-30");
        assert!(
            on_the_day.findings.is_empty(),
            "the due date itself is not late"
        );
        assert_eq!(
            on_the_day.yes,
            [Line {
                id: "RQ-one-door".into(),
                text: "debt until 2027-06-30: the door also opens from the outside".into(),
            }]
        );
        let late = ask(&folder, &ids, b"2027-07-01");
        assert!(late.yes.is_empty(), "a late debt is no line of yes");
        assert_eq!(
            late.findings,
            [Line {
                id: "RQ-one-door".into(),
                text: "debt: due on 2027-06-30: the door also opens from the outside".into(),
            }]
        );
        assert!(late.unclear.is_empty());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_debt_for_a_requirement_that_is_gone_and_a_signature_are_unclear() {
        let folder = test_folder("unclear");
        fs::write(folder.join("chips.debts/RQ-gone.txt"), DEBT).unwrap();
        fs::write(folder.join("chips.debts/RQ-one-door.txt"), DEBT).unwrap();
        fs::write(folder.join("chips.debts/RQ-one-door.txt.sig"), b"sig").unwrap();
        let ids: HashSet<&str> = ["RQ-one-door"].into();
        let answer = ask(&folder, &ids, b"2027-07-01");
        assert_eq!(answer.unclear.len(), 2, "{:?}", answer.unclear);
        assert!(
            answer.unclear[0].starts_with("chips.debts/RQ-gone.txt: "),
            "{:?}",
            answer.unclear
        );
        assert!(
            answer.unclear[1].starts_with("chips.debts/RQ-one-door.txt.sig: "),
            "{:?}",
            answer.unclear
        );
        assert!(answer.unclear[1].contains("needs no signature"));
        // The unclear debt for `RQ-gone` is no finding. The good debt for `RQ-one-door` is late, so it is.
        let ids: Vec<&str> = answer.findings.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["RQ-one-door"]);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    /// A folder without debts is no error, and the question adds nothing to the answer: no line
    /// for unclear files, no finding and no line of yes. It does not stop the answer, which exit 3
    /// would do.
    fn a_folder_without_debts_adds_nothing_to_the_answer() {
        let folder = test_folder("none");
        fs::remove_dir(folder.join("chips.debts")).unwrap();
        let ids: HashSet<&str> = ["RQ-one-door"].into();
        assert_eq!(ask(&folder, &ids, b"2027-07-01"), Answer::default());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn debt_ids_gives_the_ids_in_the_order_of_the_bytes() {
        let folder = test_folder("ids");
        fs::write(folder.join("chips.debts/RQ-one-door.txt"), DEBT).unwrap();
        // Its due date is 2000-01-01, which is past on every date, and `debt_ids` is still no refusal.
        let late: &[u8] = b"debt: 1\nrequirement: RQ-a-door\nowed: a lock\ndue-date: 2000-01-01\n";
        fs::write(folder.join("chips.debts/RQ-a-door.txt"), late).unwrap();
        let ids: HashSet<&str> = ["RQ-one-door", "RQ-a-door"].into();
        assert_eq!(
            debt_ids(&folder, &ids),
            Ok(vec!["RQ-a-door".into(), "RQ-one-door".into()])
        );
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn debt_ids_gives_the_lines_of_a_refused_debt_with_its_path() {
        let folder = test_folder("ids-refused");
        fs::write(folder.join("chips.debts/RQ-gone.txt"), DEBT).unwrap();
        let ids: HashSet<&str> = ["RQ-one-door"].into();
        let lines = debt_ids(&folder, &ids).unwrap_err();
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(
            lines[0].starts_with("chips.debts/RQ-gone.txt: "),
            "{lines:?}"
        );
        fs::remove_dir_all(&folder).unwrap();
    }
}
