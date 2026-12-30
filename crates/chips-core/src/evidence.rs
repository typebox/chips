//! Writes the lines of an item of evidence. A value of a line has the limits of a title, so that
//! no value can add a line or change another one, as `RQ-no-value-changes-another-line` says.

use crate::requirement::is_title;

/// Writes one line of an item of evidence at the start of `line`, and returns its length in bytes.
///
/// The line is the `name`, a colon, a space, the `value` and a `\n`. The name is taken as it is. It
/// returns `None` for a value that a title cannot be, as `RQ-yaml-reads-the-same-header` says, and
/// also when `line` is shorter than the line. There is no other reason. The caller gives a `line`
/// of at least `name.len() + value.len() + 3` bytes.
pub fn evidence_line(name: &[u8], value: &[u8], line: &mut [u8]) -> Option<usize> {
    if !is_title(value) {
        return None;
    }
    let len = name.len() + value.len() + 3;
    let line = line.get_mut(..len)?;
    let mut at = 0;
    let mut i = 0;
    while i < name.len() {
        line[at] = name[i];
        at += 1;
        i += 1;
    }
    line[at] = b':';
    line[at + 1] = b' ';
    at += 2;
    i = 0;
    while i < value.len() {
        line[at] = value[i];
        at += 1;
        i += 1;
    }
    line[at] = b'\n';
    Some(len)
}

/// Reads one line of an item of evidence at the start of `text`. It returns the value, and the text
/// after the line.
///
/// It returns a value only when `evidence_line` writes exactly these bytes for this `name` and this
/// value. So it returns `None` for another name, for a value that a title cannot be, and for a line
/// that has no `\n` at its end. There is no other reason.
pub fn evidence_value<'a>(name: &[u8], text: &'a [u8]) -> Option<(&'a [u8], &'a [u8])> {
    // The name, a colon and a space come first.
    let start = name.len() + 2;
    if text.len() < start {
        return None;
    }
    let mut i = 0;
    while i < name.len() {
        if text[i] != name[i] {
            return None;
        }
        i += 1;
    }
    if text[name.len()] != b':' || text[name.len() + 1] != b' ' {
        return None;
    }
    // The value ends at the first `\n`. A title has no `\n`, so that is its end.
    let mut end = start;
    while end < text.len() && text[end] != b'\n' {
        end += 1;
    }
    if end == text.len() {
        return None;
    }
    let value = &text[start..end];
    if !is_title(value) {
        return None;
    }
    Some((value, &text[end + 1..]))
}
