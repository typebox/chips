//! Reads a debt: the four lines that say what the team still owes for a requirement, and the date
//! when it is due. A debt has no signature. chips reads its lines as it reads the lines of a
//! waiver, with the number of the first wrong line.

use crate::receipt::{any, line};
use crate::{Refusal, check_document, is_date, is_id};

/// The largest debt that chips reads, in bytes: 1 MiB.
pub const DEBT_MAX: usize = 1 << 20;

/// The values of a debt, as the bytes of the file.
pub struct Debt<'a> {
    /// The id of the requirement, such as `RQ-fire-exit`.
    pub requirement: &'a [u8],
    /// What is owed, in the words of the person who wrote it.
    pub owed: &'a [u8],
    /// The due date, as `YYYY-MM-DD`.
    pub due_date: &'a [u8],
}

/// Reads a debt: the file as a whole, then the four lines, and nothing after the fourth line. The
/// line numbers start at 1.
///
/// # Errors
///
/// A [`Refusal`] with the number of the first wrong line, or with no line when the file is too
/// large or not UTF-8. A line that is missing has the number that it must have, and text after the
/// fourth line has the number 5.
pub fn read_debt(text: &[u8]) -> Result<Debt<'_>, Refusal> {
    check_document(text, DEBT_MAX)?;
    let (_, rest) = line(text, 1, "debt", |v| v == b"1", "the version is not 1")?;
    let (requirement, rest) = line(
        rest,
        2,
        "requirement",
        is_id,
        "the id is not the form of an id",
    )?;
    // What is owed has the limits of a title, and `line` checks them through `evidence_value`.
    // So `any` adds no check, as for the reason of a waiver.
    let (owed, rest) = line(rest, 3, "owed", any, "what is owed is not a title")?;
    let (due_date, rest) = line(
        rest,
        4,
        "due-date",
        is_date,
        "the date is not YYYY-MM-DD, or it is not in the calendar",
    )?;
    if !rest.is_empty() {
        return Err(Refusal::Line {
            line: 5,
            reason: "there is a line after the fourth line",
        });
    }
    Ok(Debt {
        requirement,
        owed,
        due_date,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The four lines of a good debt, with a line end after each one.
    const GOOD: &[u8] = b"debt: 1\nrequirement: RQ-fire-exit\nowed: the door also opens from the \
        outside\ndue-date: 2027-06-30\n";

    /// The refusal for `text`, which must be a wrong debt.
    fn refused(text: &[u8]) -> Refusal {
        match read_debt(text) {
            Err(refusal) => refusal,
            Ok(_) => panic!("{:?} is a debt", String::from_utf8_lossy(text)),
        }
    }

    /// `GOOD` with the line `number` (from 1) replaced by `new`, which ends with a line end.
    fn with_line(number: usize, new: &str) -> Vec<u8> {
        let text = String::from_utf8(GOOD.to_vec()).unwrap();
        let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
        lines[number - 1] = new;
        lines.concat().into_bytes()
    }

    #[test]
    fn a_good_debt_gives_its_three_values() {
        let debt = read_debt(GOOD).unwrap();
        assert_eq!(debt.requirement, b"RQ-fire-exit");
        assert_eq!(debt.owed, b"the door also opens from the outside");
        assert_eq!(debt.due_date, b"2027-06-30");
    }

    #[test]
    fn a_debt_with_a_wrong_line_names_that_line() {
        assert_eq!(
            refused(&with_line(4, "due-date: 2027-02-29\n")),
            Refusal::Line {
                line: 4,
                reason: "the date is not YYYY-MM-DD, or it is not in the calendar",
            }
        );
        assert_eq!(
            refused(&with_line(1, "debt: 2\n")),
            Refusal::Line {
                line: 1,
                reason: "the version is not 1",
            }
        );
        assert!(matches!(
            refused(&with_line(2, "requirement: RQ-Fire\n")),
            Refusal::Line { line: 2, .. }
        ));
    }

    #[test]
    fn a_line_of_what_is_owed_that_a_title_cannot_be_is_line_three() {
        for owed in [
            "owed: \n",
            "owed: -the door\n",
            "owed: [the door]\n",
            "owed: the door: later\n",
            "owed: the door: \n",
        ] {
            assert!(
                matches!(refused(&with_line(3, owed)), Refusal::Line { line: 3, .. }),
                "{owed:?} is no debt of what is owed"
            );
        }
        // A hash with no space before it is allowed in a title, so it is allowed in what is owed.
        assert!(read_debt(&with_line(3, "owed: the door#2\n")).is_ok());
    }

    #[test]
    fn a_missing_line_has_the_number_it_must_have() {
        let text = GOOD.strip_suffix(b"due-date: 2027-06-30\n").unwrap();
        assert_eq!(
            refused(text),
            Refusal::Line {
                line: 4,
                reason: "the line is missing, or it has another name or another value",
            }
        );
    }

    #[test]
    fn a_missing_line_three_is_line_three_with_the_full_text() {
        // GOOD without its third line: the fourth line is then where line three must be.
        let text: Vec<u8> = GOOD
            .split_inclusive(|b| *b == b'\n')
            .enumerate()
            .filter(|(i, _)| *i != 2)
            .flat_map(|(_, l)| l.to_vec())
            .collect();
        assert_eq!(
            refused(&text),
            Refusal::Line {
                line: 3,
                reason: "the line is missing, or it has another name or another value",
            }
        );
    }

    #[test]
    fn text_after_the_fourth_line_is_line_five() {
        let mut text = GOOD.to_vec();
        text.extend_from_slice(b"\n");
        assert_eq!(
            refused(&text),
            Refusal::Line {
                line: 5,
                reason: "there is a line after the fourth line",
            }
        );
    }

    #[test]
    fn a_file_too_large_or_not_utf8_has_no_line() {
        let mut large = GOOD.to_vec();
        large.resize(DEBT_MAX + 1, b' ');
        assert_eq!(refused(&large), Refusal::Document("the file is too large"));
        assert_eq!(
            refused(b"debt: 1\n\xff"),
            Refusal::Document("the file is not UTF-8")
        );
    }

    #[test]
    fn windows_line_ends_are_a_wrong_first_line() {
        let windows = String::from_utf8(GOOD.to_vec())
            .unwrap()
            .replace('\n', "\r\n");
        assert!(matches!(
            refused(windows.as_bytes()),
            Refusal::Line { line: 1, .. }
        ));
    }
}
