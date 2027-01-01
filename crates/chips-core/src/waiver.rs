//! Reads a waiver: the five lines that a person writes to accept that a requirement has no current
//! receipt for some time. chips reads them as it reads the lines of a receipt, with the number of
//! the first wrong line.

use crate::receipt::{any, is_fingerprint, line};
use crate::{Refusal, check_document, is_date, is_id};

/// The purpose of a signed waiver, in these exact letters. A receipt has its own purpose, so one
/// signature cannot stand for both.
pub const WAIVER_PURPOSE: &[u8] = b"chips-waiver";

/// The largest waiver that chips reads, in bytes: 1 MiB.
pub const WAIVER_MAX: usize = 1 << 20;

/// The values of a waiver, as the bytes of the file.
pub struct Waiver<'a> {
    /// The id of the requirement, such as `RQ-fire-exit`.
    pub requirement: &'a [u8],
    /// The SHA-256 of the requirement, as 64 lowercase hex digits.
    pub requirement_sha256: &'a [u8],
    /// The reason, in the words of the person who wrote it.
    pub reason: &'a [u8],
    /// The last date of the waiver, as `YYYY-MM-DD`.
    pub last_date: &'a [u8],
}

/// Reads a waiver as `chips gate-with-waivers` does: the file as a whole, then the five lines, and
/// nothing after the fifth line. The line numbers start at 1.
///
/// # Errors
///
/// A [`Refusal`] with the number of the first wrong line, or with no line when the file is too
/// large or not UTF-8. A line that is missing has the number that it must have, and text after the
/// fifth line has the number 6.
pub fn read_waiver(text: &[u8]) -> Result<Waiver<'_>, Refusal> {
    check_document(text, WAIVER_MAX)?;
    let (_, rest) = line(text, 1, "waiver", |v| v == b"1", "the version is not 1")?;
    let (requirement, rest) = line(
        rest,
        2,
        "requirement",
        is_id,
        "the id is not the form of an id",
    )?;
    let (requirement_sha256, rest) = line(
        rest,
        3,
        "requirement-sha256",
        is_fingerprint,
        "the fingerprint is not 64 characters from 0 to 9 and a to f",
    )?;
    // The reason has the limits of a title, and `line` checks them through `evidence_value`. So
    // `any` adds no check, and a reason that breaks a limit is the same wrong line as a missing one.
    let (reason, rest) = line(rest, 4, "reason", any, "the reason is not a title")?;
    let (last_date, rest) = line(
        rest,
        5,
        "last-date",
        is_date,
        "the date is not YYYY-MM-DD, or it is not in the calendar",
    )?;
    if !rest.is_empty() {
        return Err(Refusal::Line {
            line: 6,
            reason: "there is a line after the fifth line",
        });
    }
    Ok(Waiver {
        requirement,
        requirement_sha256,
        reason,
        last_date,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The five lines of a good waiver, with a line end after each one.
    const GOOD: &[u8] = b"waiver: 1\nrequirement: RQ-fire-exit\nrequirement-sha256: \
        0000000000000000000000000000000000000000000000000000000000000001\nreason: the new lamp \
        comes in March\nlast-date: 2027-03-31\n";

    /// The refusal for `text`, which must be a wrong waiver.
    fn refused(text: &[u8]) -> Refusal {
        match read_waiver(text) {
            Err(refusal) => refusal,
            Ok(_) => panic!("{:?} is a waiver", String::from_utf8_lossy(text)),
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
    fn a_good_waiver_gives_its_four_values() {
        let waiver = read_waiver(GOOD).unwrap();
        assert_eq!(waiver.requirement, b"RQ-fire-exit");
        // The fingerprint of GOOD is 63 zeros and a one, which is 64 characters.
        let fingerprint = format!("{}1", "0".repeat(63));
        assert_eq!(waiver.requirement_sha256, fingerprint.as_bytes());
        assert_eq!(waiver.reason, b"the new lamp comes in March");
        assert_eq!(waiver.last_date, b"2027-03-31");
    }

    #[test]
    fn a_waiver_with_a_wrong_line_names_that_line() {
        assert_eq!(
            refused(&with_line(5, "last-date: 2027-02-29\n")),
            Refusal::Line {
                line: 5,
                reason: "the date is not YYYY-MM-DD, or it is not in the calendar",
            }
        );
        assert_eq!(
            refused(&with_line(1, "waiver: 2\n")),
            Refusal::Line {
                line: 1,
                reason: "the version is not 1",
            }
        );
        assert!(matches!(
            refused(&with_line(2, "requirement: RQ-Fire\n")),
            Refusal::Line { line: 2, .. }
        ));
        assert!(matches!(
            refused(&with_line(3, "requirement-sha256: ABC\n")),
            Refusal::Line { line: 3, .. }
        ));
    }

    #[test]
    fn a_reason_that_a_title_cannot_be_is_line_four() {
        for reason in [
            "reason: \n",
            "reason: -the lamp\n",
            "reason: [lamp]\n",
            "reason: a: b\n",
        ] {
            assert!(
                matches!(
                    refused(&with_line(4, reason)),
                    Refusal::Line { line: 4, .. }
                ),
                "{reason:?} is no reason"
            );
        }
        // A hash with no space before it is allowed in a title, so it is allowed in a reason.
        assert!(read_waiver(&with_line(4, "reason: a#b\n")).is_ok());
    }

    #[test]
    fn a_reason_with_a_space_and_a_hash_is_line_four_with_the_full_text() {
        for reason in ["reason: the lamp #7\n", "reason: the door: later\n"] {
            assert_eq!(
                refused(&with_line(4, reason)),
                Refusal::Line {
                    line: 4,
                    reason: "the line is missing, or it has another name or another value",
                },
                "{reason:?}"
            );
        }
    }

    #[test]
    fn a_missing_line_four_is_line_four_with_the_full_text() {
        // GOOD without its fourth line: the fifth line is then where line four must be.
        let text: Vec<u8> = GOOD
            .split_inclusive(|b| *b == b'\n')
            .enumerate()
            .filter(|(i, _)| *i != 3)
            .flat_map(|(_, l)| l.to_vec())
            .collect();
        assert_eq!(
            refused(&text),
            Refusal::Line {
                line: 4,
                reason: "the line is missing, or it has another name or another value",
            }
        );
    }

    #[test]
    fn a_missing_line_has_the_number_it_must_have() {
        let text = GOOD.strip_suffix(b"last-date: 2027-03-31\n").unwrap();
        assert_eq!(
            refused(text),
            Refusal::Line {
                line: 5,
                reason: "the line is missing, or it has another name or another value",
            }
        );
    }

    #[test]
    fn text_after_the_fifth_line_is_line_six() {
        let mut text = GOOD.to_vec();
        text.extend_from_slice(b"\n");
        assert_eq!(
            refused(&text),
            Refusal::Line {
                line: 6,
                reason: "there is a line after the fifth line",
            }
        );
    }

    #[test]
    fn a_file_that_is_not_a_waiver_in_form_has_no_line_when_it_is_too_large_or_not_utf8() {
        let mut large = GOOD.to_vec();
        large.resize(WAIVER_MAX + 1, b' ');
        assert_eq!(refused(&large), Refusal::Document("the file is too large"));
        assert_eq!(
            refused(b"waiver: 1\n\xff"),
            Refusal::Document("the file is not UTF-8")
        );
    }

    #[test]
    fn windows_line_ends_and_a_missing_line_end_are_wrong_lines() {
        let windows = String::from_utf8(GOOD.to_vec())
            .unwrap()
            .replace('\n', "\r\n");
        assert!(matches!(
            refused(windows.as_bytes()),
            Refusal::Line { line: 1, .. }
        ));
        let no_end = GOOD.strip_suffix(b"\n").unwrap();
        assert!(matches!(refused(no_end), Refusal::Line { line: 5, .. }));
    }
}
