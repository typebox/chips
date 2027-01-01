//! Reads an approval: the four lines in which a person says yes to the exact text of a requirement
//! and its tests. chips reads them as it reads the lines of a waiver, with the number of the first
//! wrong line.

use crate::receipt::{is_fingerprint, line};
use crate::{Refusal, check_document, is_id};

/// The purpose of a signed approval, in these exact letters. A receipt and a waiver have their own
/// purposes, so a signature of one of them is no approval.
pub const APPROVAL_PURPOSE: &[u8] = b"chips-approval";

/// The largest approval that chips reads, in bytes: 1 MiB.
pub const APPROVAL_MAX: usize = 1 << 20;

/// The values of an approval, as the bytes of the file.
pub struct Approval<'a> {
    /// The id of the requirement, such as `RQ-fire-exit`.
    pub requirement: &'a [u8],
    /// The SHA-256 of the requirement, as 64 lowercase hex digits.
    pub requirement_sha256: &'a [u8],
    /// The SHA-256 of the list of the files with the tests of the requirement, as 64 lowercase hex
    /// digits.
    pub tests_sha256: &'a [u8],
}

/// Reads an approval: the file as a whole, then the four lines, and nothing after the fourth line.
/// The line numbers start at 1.
///
/// # Errors
///
/// A [`Refusal`] with the number of the first wrong line, or with no line when the file is too
/// large or not UTF-8. A line that is missing has the number that it must have, and text after the
/// fourth line has the number 5.
pub fn read_approval(text: &[u8]) -> Result<Approval<'_>, Refusal> {
    check_document(text, APPROVAL_MAX)?;
    let (_, rest) = line(text, 1, "approval", |v| v == b"1", "the version is not 1")?;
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
    let (tests_sha256, rest) = line(
        rest,
        4,
        "tests-sha256",
        is_fingerprint,
        "the fingerprint is not 64 characters from 0 to 9 and a to f",
    )?;
    if !rest.is_empty() {
        return Err(Refusal::Line {
            line: 5,
            reason: "there is a line after the fourth line",
        });
    }
    Ok(Approval {
        requirement,
        requirement_sha256,
        tests_sha256,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The four lines of a good approval, with a line end after each one.
    const GOOD: &[u8] = b"approval: 1\nrequirement: RQ-fire-exit\nrequirement-sha256: \
        34736cc74d3c47d49bac78eb6a54d825635cef60c8962ce1ac8530f52f3df15e\ntests-sha256: \
        37b366be09b1521873fdf0621223a9c3970a2a2c4b0acdb5fc996ec8d7e38ba0\n";

    #[test]
    fn a_good_approval_gives_its_three_values() {
        let approval = read_approval(GOOD).unwrap();
        assert_eq!(approval.requirement, b"RQ-fire-exit");
        assert_eq!(
            approval.requirement_sha256,
            b"34736cc74d3c47d49bac78eb6a54d825635cef60c8962ce1ac8530f52f3df15e"
        );
        assert_eq!(
            approval.tests_sha256,
            b"37b366be09b1521873fdf0621223a9c3970a2a2c4b0acdb5fc996ec8d7e38ba0"
        );
    }

    #[test]
    fn a_wrong_line_has_its_number_and_text_after_the_fourth_is_line_five() {
        let version = String::from_utf8(GOOD.to_vec())
            .unwrap()
            .replace("approval: 1", "approval: 01");
        assert_eq!(
            read_approval(version.as_bytes()).err(),
            Some(Refusal::Line {
                line: 1,
                reason: "the version is not 1",
            })
        );
        let extra = [GOOD, b"x\n"].concat();
        assert_eq!(
            read_approval(&extra).err(),
            Some(Refusal::Line {
                line: 5,
                reason: "there is a line after the fourth line",
            })
        );
        let no_end = GOOD.strip_suffix(b"\n").unwrap();
        assert!(matches!(
            read_approval(no_end).err(),
            Some(Refusal::Line { line: 4, .. })
        ));
    }
}
