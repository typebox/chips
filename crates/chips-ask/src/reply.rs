//! The check of a record, which `chips reply` runs on a folder. `chips ask` runs the same check on
//! the folder that it has just written, so that both commands always say the same.

use crate::MAX_FILE;
use crate::record::read_record;
use crate::text::complete_text;
use chips_core::{file_bytes, refusal_message, sha256_hex};
use chips_plugin::{Exit, report};
use std::ffi::OsStr;
use std::io::{self, Write};
use std::path::Path;

/// Checks the record in the folder `record`, in the order of the steps of the puzzle: the file
/// `record.txt`, then the two fingerprints, then the reply. A wrong `record.txt` stops the check
/// there. For the two files, each wrong one gets its line, so both are named.
///
/// # Errors
///
/// The error of writing the text to `out`.
pub fn check(record: &OsStr, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
    // An empty name would be the folder in which chips runs, so it is refused before any file is read.
    if record.is_empty() {
        let line = "/record.txt: the name of the record is empty".to_string();
        return report(err, &[line]);
    }
    let shown = record.to_string_lossy().into_owned();
    let dir = Path::new(record);
    let text = match read_file(&dir.join("record.txt"), &format!("{shown}/record.txt")) {
        Ok(bytes) => bytes,
        Err(line) => return report(err, &[line]),
    };
    let record = match read_record(&text) {
        Ok(record) => record,
        Err(refusal) => {
            let line = refusal_message(format!("{shown}/record.txt"), &refusal);
            return report(err, &[line]);
        }
    };
    let request_name = format!("{shown}/request.json");
    let reply_name = format!("{shown}/reply.json");
    let request = read_file(&dir.join("request.json"), &request_name);
    let reply = read_file(&dir.join("reply.json"), &reply_name);
    let mut lines = Vec::new();
    let request = kept_if_fingerprint(request, &request_name, record.request_sha256, &mut lines);
    let reply = kept_if_fingerprint(reply, &reply_name, record.reply_sha256, &mut lines);
    let (Some(_), Some(reply)) = (request, reply) else {
        return report(err, &lines);
    };
    if record.status != 200 {
        let line = format!("{reply_name}: the status is {}, not 200", record.status);
        return report(err, &[line]);
    }
    match complete_text(&reply) {
        Ok(text) => {
            writeln!(out, "{text}")?;
            Ok(Exit::Pass)
        }
        Err(reason) => report(err, &[format!("{reply_name}: {reason}")]),
    }
}

/// Reads one file of a record, as a line of standard error when it cannot be read. `shown` is the
/// path in the words of the message, such as `record/request.json`.
pub(crate) fn read_file(path: &Path, shown: &str) -> Result<Vec<u8>, String> {
    let bytes = file_bytes(path, MAX_FILE).map_err(|e| format!("{shown}: {e}"))?;
    if bytes.len() > MAX_FILE {
        return Err(format!("{shown}: it is larger than 16 MiB"));
    }
    Ok(bytes)
}

/// The bytes of a file when they have the fingerprint that the record keeps. Otherwise a line for
/// the file is added to `lines`: its read error, or that its fingerprint is not the one kept.
fn kept_if_fingerprint(
    file: Result<Vec<u8>, String>,
    shown: &str,
    expected: &str,
    lines: &mut Vec<String>,
) -> Option<Vec<u8>> {
    match file {
        Ok(bytes) if sha256_hex(&bytes[..]).is_ok_and(|hex| hex == expected) => Some(bytes),
        Ok(_) => {
            lines.push(format!(
                "{shown}: the fingerprint is not the one in record.txt"
            ));
            None
        }
        Err(line) => {
            lines.push(line);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::check;
    use chips_plugin::Exit;
    use std::ffi::OsStr;

    #[test]
    fn an_empty_record_name_reads_no_file_and_ends_with_3() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = check(OsStr::new(""), &mut out, &mut err).unwrap();
        assert_eq!(exit, Exit::Error);
        assert!(out.is_empty());
        let err = String::from_utf8(err).unwrap();
        assert!(err.starts_with("/record.txt: "), "{err}");
        assert_eq!(err.lines().count(), 1);
    }
}
