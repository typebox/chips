//! The file `record.txt` of a record. It has exactly six lines, each with its line end, and it says
//! how the other two files belong together. Each line is checked on its own, so the first wrong
//! line is the one that the message names.

use crate::VERSION;
use crate::address::is_address;
use chips_core::{Refusal, is_fingerprint};

/// The values of a record, as the six lines of `record.txt` give them.
#[derive(Debug, PartialEq, Eq)]
pub struct Record<'a> {
    /// The address that the call went to, as the text of the line `address`.
    pub address: &'a str,
    /// The fingerprint of `request.json`.
    pub request_sha256: &'a str,
    /// The number with which the service answered, such as 200.
    pub status: u16,
    /// The fingerprint of `reply.json`.
    pub reply_sha256: &'a str,
}

/// The bytes of `record.txt` for these values. Each line ends with one `\n`.
pub fn record_text(address: &str, request_sha256: &str, status: u16, reply_sha256: &str) -> String {
    format!(
        "record: 1\naddress: {address}\nversion: {VERSION}\nrequest-sha256: {request_sha256}\nstatus: {status}\nreply-sha256: {reply_sha256}\n"
    )
}

/// Reads `record.txt`, and checks each of its six lines, and that nothing comes after them.
///
/// # Errors
///
/// A [`Refusal`] with the number of the first wrong line. A line that is missing, or has no line
/// end, is wrong too.
pub fn read_record(text: &[u8]) -> Result<Record<'_>, Refusal> {
    let mut rest = text;
    if take_line(&mut rest, 1)? != "record: 1" {
        return Err(wrong(1, "the first line is not record: 1"));
    }
    let address = field(
        &mut rest,
        2,
        "address: ",
        is_address,
        "the address is not clear",
    )?;
    if take_line(&mut rest, 3)? != format!("version: {VERSION}") {
        return Err(wrong(3, "the version is not the version of this form"));
    }
    let request_sha256 = field(
        &mut rest,
        4,
        "request-sha256: ",
        is_fingerprint_text,
        FINGERPRINT,
    )?;
    let status = field(&mut rest, 5, "status: ", is_status, STATUS)?
        .parse::<u16>()
        .map_err(|_| wrong(5, STATUS))?;
    let reply_sha256 = field(
        &mut rest,
        6,
        "reply-sha256: ",
        is_fingerprint_text,
        FINGERPRINT,
    )?;
    if !rest.is_empty() {
        return Err(wrong(7, "there is a line after the sixth line"));
    }
    Ok(Record {
        address,
        request_sha256,
        status,
        reply_sha256,
    })
}

const FINGERPRINT: &str = "the fingerprint is not 64 characters from 0 to 9 and a to f";
const STATUS: &str = "the status is not three digits, and the first one is not 0";

fn wrong(line: usize, reason: &'static str) -> Refusal {
    Refusal::Line { line, reason }
}

/// Takes the next line from `rest`, without its line end, and moves `rest` past it. A line without
/// a line end is the line that is missing, or that has no end.
fn take_line<'a>(rest: &mut &'a [u8], number: usize) -> Result<&'a str, Refusal> {
    let Some(at) = rest.iter().position(|&b| b == b'\n') else {
        return Err(wrong(number, "the line is missing, or it has no line end"));
    };
    let (line, after) = (&rest[..at], &rest[at + 1..]);
    *rest = after;
    std::str::from_utf8(line).map_err(|_| wrong(number, "the line is not UTF-8"))
}

/// Takes a line that starts with `name`, and whose value `accepts`. It returns the value.
fn field<'a>(
    rest: &mut &'a [u8],
    number: usize,
    name: &str,
    accepts: fn(&str) -> bool,
    reason: &'static str,
) -> Result<&'a str, Refusal> {
    match take_line(rest, number)?.strip_prefix(name) {
        Some(value) if accepts(value) => Ok(value),
        _ => Err(wrong(number, reason)),
    }
}

fn is_fingerprint_text(text: &str) -> bool {
    is_fingerprint(text.as_bytes())
}

/// Three digits, and the first one is not 0.
fn is_status(text: &str) -> bool {
    text.len() == 3 && text.bytes().all(|b| b.is_ascii_digit()) && !text.starts_with('0')
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "c751fe7a82aabbebc1c5a4f3fd27c544fa0c1b1f2f0a9c26ebb2936738b3da29";

    #[test]
    fn a_record_text_reads_back_with_its_values() {
        let text = record_text("https://h/v1", SHA, 200, SHA);
        let record = read_record(text.as_bytes()).unwrap();
        assert_eq!(
            record,
            Record {
                address: "https://h/v1",
                request_sha256: SHA,
                status: 200,
                reply_sha256: SHA,
            }
        );
    }

    #[test]
    fn the_first_wrong_line_is_the_one_named() {
        let good = record_text("https://h/v1", SHA, 200, SHA);
        let lines: Vec<&str> = good.lines().collect();
        let line = |n: usize, with: &str| {
            let mut changed = lines.clone();
            changed[n - 1] = with;
            changed.iter().map(|l| format!("{l}\n")).collect::<String>()
        };
        let number = |text: String| match read_record(text.as_bytes()) {
            Err(Refusal::Line { line, .. }) => line,
            other => panic!("{other:?}"),
        };
        assert_eq!(number(line(2, "address: http://h/v1")), 2);
        assert_eq!(
            number(line(4, &format!("request-sha256: {}", &SHA[..63]))),
            4
        );
        assert_eq!(number(line(5, "status: 0200")), 5);
        assert_eq!(number(line(5, "status: 20")), 5);
        assert_eq!(number(good.clone().replace('\n', "\r\n")), 1);
        assert_eq!(number(good.trim_end_matches('\n').to_string()), 6);
        assert_eq!(number(format!("{good}x\n")), 7);
    }
}
