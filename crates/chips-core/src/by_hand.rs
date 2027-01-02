//! Reads a file by hand: the three lines that say how a person shows a requirement without a test.
//! A file by hand has no signature and no date, because it says how to look and not that anybody
//! looked. chips reads its lines as it reads a debt, with the number of the first wrong line.

use crate::receipt::{any, line};
use crate::{Refusal, check_document, is_id};

/// The largest file by hand that chips reads, in bytes: 1 MiB.
pub const BY_HAND_MAX: usize = 1 << 20;

/// The values of a file by hand, as the bytes of the file.
pub struct ByHand<'a> {
    /// The id of the requirement, such as `RQ-exit-sign`.
    pub requirement: &'a [u8],
    /// How a person shows the requirement, in the words of the person who wrote it.
    pub how: &'a [u8],
}

/// Reads a file by hand: the file as a whole, then the three lines, and nothing after the third
/// line. The line numbers start at 1.
///
/// # Errors
///
/// A [`Refusal`] with the number of the first wrong line, or with no line when the file is too
/// large or not UTF-8. A line that is missing has the number that it must have, and text after the
/// third line has the number 4.
pub fn read_by_hand(text: &[u8]) -> Result<ByHand<'_>, Refusal> {
    check_document(text, BY_HAND_MAX)?;
    let (_, rest) = line(text, 1, "by-hand", |v| v == b"1", "the version is not 1")?;
    let (requirement, rest) = line(
        rest,
        2,
        "requirement",
        is_id,
        "the id is not the form of an id",
    )?;
    // The words of how have the limits of a title, and `line` checks them through `evidence_value`.
    // So `any` adds no check, as for what is owed in a debt.
    let (how, rest) = line(rest, 3, "how", any, "how it is shown is not a title")?;
    if !rest.is_empty() {
        return Err(Refusal::Line {
            line: 4,
            reason: "there is a line after the third line",
        });
    }
    Ok(ByHand { requirement, how })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three lines of a good file by hand.
    const GOOD: &[u8] = b"by-hand: 1\nrequirement: RQ-exit-sign\nhow: Mia reads the sign on the \
        first Monday\n";

    /// The refusal for `text`, which must be a wrong file by hand.
    fn refused(text: &[u8]) -> Refusal {
        match read_by_hand(text) {
            Err(refusal) => refusal,
            Ok(_) => panic!("{:?} is a file by hand", String::from_utf8_lossy(text)),
        }
    }

    #[test]
    fn a_good_file_gives_its_requirement_and_how() {
        let file = read_by_hand(GOOD).unwrap();
        assert_eq!(file.requirement, b"RQ-exit-sign");
        assert_eq!(file.how, b"Mia reads the sign on the first Monday");
    }

    #[test]
    fn a_wrong_line_names_its_number() {
        let text = GOOD.to_vec();
        let lines: Vec<&[u8]> = text.split_inclusive(|b| *b == b'\n').collect();
        let with = |n: usize, new: &[u8]| {
            let mut v = Vec::new();
            for (i, l) in lines.iter().enumerate() {
                v.extend_from_slice(if i + 1 == n { new } else { l });
            }
            v
        };
        assert_eq!(
            refused(&with(1, b"by-hand: 2\n")),
            Refusal::Line {
                line: 1,
                reason: "the version is not 1",
            }
        );
        assert!(matches!(
            refused(&with(2, b"requirement: RQ-Exit\n")),
            Refusal::Line { line: 2, .. }
        ));
        assert!(matches!(
            refused(&with(3, b"how: -the sign\n")),
            Refusal::Line { line: 3, .. }
        ));
    }

    #[test]
    fn text_after_the_third_line_is_line_four() {
        let mut text = GOOD.to_vec();
        text.extend_from_slice(b"\n");
        assert_eq!(
            refused(&text),
            Refusal::Line {
                line: 4,
                reason: "there is a line after the third line",
            }
        );
    }

    #[test]
    fn a_file_too_large_or_not_utf8_has_no_line() {
        let mut large = GOOD.to_vec();
        large.resize(BY_HAND_MAX + 1, b' ');
        assert_eq!(refused(&large), Refusal::Document("the file is too large"));
        assert_eq!(
            refused(b"by-hand: 1\n\xff"),
            Refusal::Document("the file is not UTF-8")
        );
    }
}
