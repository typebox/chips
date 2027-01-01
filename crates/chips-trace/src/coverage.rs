//! Reads a coverage report in the form LCOV. chips keeps the path of each record and the lines that
//! ran. Every other line means nothing to chips, such as `TN:`, `FNDA:` or an empty line.

use crate::Bad;

/// One record of the report: the path of a file, and each line of it that ran.
pub struct Record {
    /// The path after `SF:`, as the tool wrote it.
    pub path: String,
    /// The number of the line with `SF:`, from 1.
    pub line: usize,
    /// Each `DA` with a count of more than 0. A file can have more than one record, and each is kept.
    pub ran: Vec<Ran>,
}

/// One `DA` of a record, whose count is more than 0.
pub struct Ran {
    /// The number of the line in the file, from 1. A number too large for 64 bits is the largest.
    pub number: u64,
    /// The number of the `DA` line in the report, from 1.
    pub at: usize,
}

/// Reads the whole report. Each record must end before the next one starts, and the last one must
/// end too. The first wrong line is the answer, so the form of each line is checked in order.
///
/// # Errors
///
/// The first wrong line, with its number. A report with no record, or with a last record that has
/// no end, is wrong with no line number.
pub fn read_report(text: &str) -> Result<Vec<Record>, Bad> {
    // The editor of a Windows file can put one U+FEFF at its start. It is not a part of a line.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut records = Vec::new();
    let mut open: Option<Record> = None;
    for (index, raw) in text.split('\n').enumerate() {
        let at = index + 1;
        // A `\r` before the `\n` is a part of the line end on Windows, so it is not a part of the line.
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some(path) = line.strip_prefix("SF:") {
            if open.is_some() {
                return Err(Bad::at(at, "a record starts before the record above ends"));
            }
            if path.is_empty() {
                return Err(Bad::at(at, "the path after SF: is empty"));
            }
            open = Some(Record {
                path: path.to_string(),
                line: at,
                ran: Vec::new(),
            });
        } else if line == "end_of_record" {
            match open.take() {
                Some(record) => records.push(record),
                None => return Err(Bad::at(at, "end_of_record is not in a record")),
            }
        } else if let Some(da) = line.strip_prefix("DA:") {
            let Some(record) = open.as_mut() else {
                return Err(Bad::at(at, "DA is not in a record"));
            };
            let (number, ran) = count_line(da).map_err(|reason| Bad::at(at, reason))?;
            if ran {
                record.ran.push(Ran { number, at });
            }
        }
    }
    if open.is_some() {
        return Err(Bad::whole("the last record has no end_of_record"));
    }
    if records.is_empty() {
        return Err(Bad::whole("there is no record"));
    }
    Ok(records)
}

/// Reads the words after `DA:`: a line, a comma and a count, both with only digits. Text after a
/// second comma means nothing. It gives the line, and whether the count is more than 0.
fn count_line(da: &str) -> Result<(u64, bool), &'static str> {
    let (line, rest) = da.split_once(',').ok_or("DA has no comma and no count")?;
    if !is_digits(line) {
        return Err("the line of DA is not a number");
    }
    let number = value(line);
    if number == 0 {
        return Err("DA has the line 0");
    }
    // `split` always gives a first part, which is the count before any second comma.
    let count = rest.split(',').next().unwrap_or("");
    if !is_digits(count) {
        return Err("the count of DA is not a number");
    }
    Ok((number, count.bytes().any(|byte| byte != b'0')))
}

/// Whether the text is one or more digits, and nothing else.
fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// The value of digits, which is the largest number when it does not fit in 64 bits.
fn value(digits: &str) -> u64 {
    digits.bytes().fold(0u64, |number, byte| {
        number
            .saturating_mul(10)
            .saturating_add(u64::from(byte - b'0'))
    })
}
