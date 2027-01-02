//! Reads a receipt, and the six lines of an item of evidence that a receipt holds. `chips receipt`,
//! `chips verify-receipt` and the lock of day 10 all read them the same way. The line reader
//! [`line`] is also the one that reads a waiver, in `waiver.rs`, a debt, in `debt.rs`, an
//! approval, in `approval.rs`, and a file by hand, in `by_hand.rs`.

use crate::{MAX_LEN, Refusal, evidence_value, is_id};

/// The first line of a receipt. It is 11 bytes, so a receipt can be 11 bytes larger than the
/// evidence in it.
pub const RECEIPT_LINE: &[u8] = b"receipt: 1\n";

/// The largest receipt: the largest evidence, with the line `receipt: 1` before it.
pub const RECEIPT_MAX: usize = MAX_LEN + RECEIPT_LINE.len();

/// The purpose of a signed receipt, in these exact letters. A signature for another purpose is no
/// signature of a receipt.
pub const RECEIPT_PURPOSE: &[u8] = b"chips-receipt";

/// Checks the file as a whole: it has at most `max` bytes, and it is UTF-8. A file that fails this
/// has no line number in its message, so this comes before the lines.
pub fn check_document(text: &[u8], max: usize) -> Result<(), Refusal> {
    if text.len() > max {
        return Err(Refusal::Document("the file is too large"));
    }
    if std::str::from_utf8(text).is_err() {
        return Err(Refusal::Document("the file is not UTF-8"));
    }
    Ok(())
}

/// The values of an item of evidence, as the bytes of the file. The gate compares the id and the two
/// fingerprints. The verdict is checked when it is read, and the tool and its version are only
/// read: nothing compares them, and `chips chain` shows them.
pub struct Item<'a> {
    /// The id of the requirement, such as `RQ-one-door`.
    pub id: &'a [u8],
    /// The SHA-256 of the requirement, as 64 lowercase hex digits.
    pub requirement_sha256: &'a [u8],
    /// The SHA-256 of the build, as 64 lowercase hex digits.
    pub build_sha256: &'a [u8],
    /// The verdict: `pass`, or `fail` when `pass_only` is false.
    pub verdict: &'a [u8],
    /// The name of the tool, as the evidence has it.
    pub tool: &'a [u8],
    /// The version of the tool, as the evidence has it.
    pub tool_version: &'a [u8],
}

/// Reads the six lines of an item of evidence, in the order that `chips evidence` writes them, and
/// nothing after the sixth line. The first of the six lines has the number `first`. With
/// `pass_only`, the verdict must be `pass`, and `fail` is a wrong line.
pub fn read_item(text: &[u8], first: usize, pass_only: bool) -> Result<Item<'_>, Refusal> {
    let (verdict_ok, verdict_reason): (fn(&[u8]) -> bool, &'static str) = if pass_only {
        (is_pass, "the verdict is not pass")
    } else {
        (is_verdict, "the verdict is not pass or fail")
    };
    let (id, rest) = line(
        text,
        first,
        "requirement",
        is_id,
        "the id is not the form of an id",
    )?;
    let (requirement_sha256, rest) = line(
        rest,
        first + 1,
        "requirement-sha256",
        is_fingerprint,
        "the fingerprint is not 64 characters from 0 to 9 and a to f",
    )?;
    let (build_sha256, rest) = line(
        rest,
        first + 2,
        "build-sha256",
        is_fingerprint,
        "the fingerprint is not 64 characters from 0 to 9 and a to f",
    )?;
    let (verdict, rest) = line(rest, first + 3, "verdict", verdict_ok, verdict_reason)?;
    let (tool, rest) = line(rest, first + 4, "tool", any, "")?;
    let (tool_version, rest) = line(rest, first + 5, "tool-version", any, "")?;
    if !rest.is_empty() {
        return Err(Refusal::Line {
            line: first + 6,
            reason: "there is a line after the sixth line",
        });
    }
    Ok(Item {
        id,
        requirement_sha256,
        build_sha256,
        verdict,
        tool,
        tool_version,
    })
}

/// Reads a receipt as `chips verify-receipt` does: the line `receipt: 1`, then six lines of evidence
/// with the verdict `pass`, and nothing after the sixth line. The line numbers start at 1. The
/// caller checks the file as a whole with [`check_document`] first.
///
/// # Errors
///
/// A [`Refusal`] with the number of the first wrong line. When the text does not start with
/// `receipt: 1`, the first line is wrong, and its number is 1.
pub fn read_receipt(text: &[u8]) -> Result<Item<'_>, Refusal> {
    let Some(evidence) = text.strip_prefix(RECEIPT_LINE) else {
        return Err(Refusal::Line {
            line: 1,
            reason: "the first line is not receipt: 1",
        });
    };
    read_item(evidence, 2, true)
}

/// Reads line `number` of `text`, which must be `name` with a value that `accepts` takes. It
/// returns the value, and the text after the line.
pub(crate) fn line<'a>(
    text: &'a [u8],
    number: usize,
    name: &str,
    accepts: fn(&[u8]) -> bool,
    reason: &'static str,
) -> Result<(&'a [u8], &'a [u8]), Refusal> {
    let Some((value, rest)) = evidence_value(name.as_bytes(), text) else {
        return Err(Refusal::Line {
            line: number,
            reason: "the line is missing, or it has another name or another value",
        });
    };
    if !accepts(value) {
        return Err(Refusal::Line {
            line: number,
            reason,
        });
    }
    Ok((value, rest))
}

/// Whether `text` is a fingerprint: 64 characters from `0` to `9` and `a` to `f`.
pub fn is_fingerprint(text: &[u8]) -> bool {
    text.len() == 64 && text.iter().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `text` is a verdict that `chips evidence` writes: `pass` or `fail`.
fn is_verdict(text: &[u8]) -> bool {
    text == b"pass" || text == b"fail"
}

/// Whether `text` is the verdict `pass`, the only one that a receipt has.
fn is_pass(text: &[u8]) -> bool {
    text == b"pass"
}

/// Accepts every value. The value of a tool is already checked when `evidence_value` reads it.
pub(crate) fn any(_: &[u8]) -> bool {
    true
}
