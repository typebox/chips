//! The form of `git diff` that `chips touched` reads. The whole diff is read first, and the first
//! line that is not of the form is the answer, with its number. Text outside of a file, such as
//! a message, is not looked at, except for the starts that chips cannot read: a change with one of
//! them would look as if it touched nothing.

use chips_trace::clear_form;
use std::collections::HashSet;

/// The byte order mark that an editor can put at the start of a file. It does not count.
const BOM: &[u8] = b"\xEF\xBB\xBF";

/// The starts of the lines outside of a hunk that chips refuses. Each one is a change that chips
/// cannot read, such as a binary file or a submodule, so it is refused rather than left out.
const REFUSED: &[&[u8]] = &[
    b"rename from ",
    b"copy from ",
    b"Binary files ",
    b"GIT binary patch",
    b"diff --cc ",
    b"diff --combined ",
    b"* Unmerged path ",
    b"Submodule ",
    b"+++ ",
    b"@@",
];

/// A line that is wrong: its number from 1, or the number after the last line when the diff ends
/// too early, and what is wrong with it.
#[derive(Debug)]
pub struct Wrong {
    /// The number of the line.
    pub line: usize,
    /// What is wrong, in words.
    pub reason: String,
}

impl Wrong {
    /// A wrong line with its number and its reason.
    pub fn at(line: usize, reason: impl Into<String>) -> Wrong {
        Wrong {
            line,
            reason: reason.into(),
        }
    }
}

/// How a file changes. A new file has `/dev/null` before, and a removed file has it after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The file is there before and after the change.
    Changed,
    /// The file is new.
    New,
    /// The file is removed.
    Removed,
}

/// What a line of a hunk does to the lines of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// A line on both sides, which starts with a space or is empty.
    Same,
    /// A line that the change removes, which starts with `-`. It has a number before the change.
    Old,
    /// A line that the change adds, which starts with `+`.
    New,
}

/// One file of the diff, with its hunks.
#[derive(Debug)]
pub struct File<'a> {
    /// The path in the folder, with `/` between its parts. It is the old path, or the new one for a
    /// new file.
    pub path: String,
    /// How the file changes.
    pub kind: Kind,
    /// The number of the line `--- `.
    pub minus: usize,
    /// The number of the line `+++ `.
    pub plus: usize,
    /// The hunks, in the order of their old lines.
    pub hunks: Vec<Hunk<'a>>,
}

/// One hunk: the old lines it starts at, and its lines.
#[derive(Debug)]
pub struct Hunk<'a> {
    /// The number of the line `@@`.
    pub line: usize,
    /// The first number of the old lines, as the header says it.
    pub old_first: u64,
    /// The count of the old lines, as the header says it.
    pub old_count: u64,
    /// The lines of the hunk, without the `\` lines that mean nothing.
    pub body: Vec<Body<'a>>,
}

/// One line of a hunk.
#[derive(Debug)]
pub struct Body<'a> {
    /// The number of the line in the diff.
    pub line: usize,
    /// What the line does.
    pub sign: Sign,
    /// The text after the sign, with no `\r` at its end.
    pub text: &'a [u8],
}

impl Hunk<'_> {
    /// The last old line of the hunk. With no old line, it is the line before the new lines.
    fn end(&self) -> u64 {
        if self.old_count > 0 {
            self.old_first + self.old_count - 1
        } else {
            self.old_first
        }
    }
}

/// The number of the first old line of a hunk in the file. With no old line, the new lines come
/// after `old_first`, so the next old line is the one after it.
pub fn cursor(hunk: &Hunk<'_>) -> u64 {
    if hunk.old_count > 0 {
        hunk.old_first
    } else {
        hunk.old_first + 1
    }
}

/// The lines of a text, each without its `\n` and without one `\r` before it. A text that ends
/// with a `\n` has no line after it, and an empty text has no line.
pub fn lines_of(text: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = text.split(|byte| *byte == b'\n').collect();
    if text.is_empty() || text.ends_with(b"\n") {
        lines.pop();
    }
    lines
        .into_iter()
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
        .collect()
}

/// Reads the whole diff in its form. The files are in the order of the diff.
///
/// # Errors
///
/// The first line that is not of the form, with its number and its reason.
pub fn read(bytes: &[u8]) -> Result<Vec<File<'_>>, Wrong> {
    let text = bytes.strip_prefix(BOM).unwrap_or(bytes);
    let lines = lines_of(text);
    let mut files = Vec::new();
    let mut seen = HashSet::new();
    let mut at = 0;
    while let Some(&line) = lines.get(at) {
        if line.starts_with(b"--- ") {
            let (file, next) = read_file(&lines, at, &mut seen)?;
            files.push(file);
            at = next;
        } else {
            if REFUSED.iter().any(|start| line.starts_with(start)) {
                return Err(Wrong::at(
                    at + 1,
                    "chips cannot read this kind of change, or a hunk or +++ is not after ---",
                ));
            }
            at += 1;
        }
    }
    Ok(files)
}

/// Reads one file that starts with the line `--- ` at `at`. It gives the file and the index of the
/// line after its last hunk.
fn read_file<'a>(
    lines: &[&'a [u8]],
    at: usize,
    seen: &mut HashSet<String>,
) -> Result<(File<'a>, usize), Wrong> {
    let minus = at + 1;
    let old = side(&lines[at][4..], b"a/").map_err(|reason| Wrong::at(minus, reason))?;
    // A second copy is wrong at its `--- ` line, whatever the lines after it say.
    if let Some(path) = &old
        && seen.contains(path)
    {
        return Err(Wrong::at(minus, "the file is in the diff two times"));
    }
    let plus_at = at + 1;
    let Some(&plus_line) = lines.get(plus_at).filter(|line| line.starts_with(b"+++ ")) else {
        return Err(Wrong::at(plus_at + 1, "the line after --- is not +++"));
    };
    let new = side(&plus_line[4..], b"b/").map_err(|reason| Wrong::at(plus_at + 1, reason))?;
    let (kind, path) = match (old, new) {
        (Some(a), Some(b)) if a == b => (Kind::Changed, a),
        (Some(_), Some(_)) => {
            return Err(Wrong::at(
                plus_at + 1,
                "the paths of --- and +++ are not the same",
            ));
        }
        (None, Some(b)) => (Kind::New, b),
        (Some(a), None) => (Kind::Removed, a),
        (None, None) => return Err(Wrong::at(plus_at + 1, "both paths are /dev/null")),
    };
    // The first line with a path of the file is the one that a second copy is wrong at.
    let first_path_line = if kind == Kind::New {
        plus_at + 1
    } else {
        minus
    };
    if !seen.insert(path.clone()) {
        return Err(Wrong::at(
            first_path_line,
            "the file is in the diff two times",
        ));
    }
    let mut hunks: Vec<Hunk<'a>> = Vec::new();
    let mut at = plus_at + 1;
    loop {
        match lines.get(at) {
            Some(&line) if line.starts_with(b"@@") => {
                let (hunk, next) = read_hunk(lines, at, kind, hunks.last())?;
                hunks.push(hunk);
                at = next;
            }
            Some(&line) if !hunks.is_empty() && may_follow_a_hunk(line) => break,
            None if !hunks.is_empty() => break,
            _ => return Err(Wrong::at(at + 1, "the paths are not followed by a hunk")),
        }
    }
    let file = File {
        path,
        kind,
        minus,
        plus: plus_at + 1,
        hunks,
    };
    Ok((file, at))
}

/// Whether a line that is not a hunk line can come after a hunk: the start of the next file, the
/// line `-- ` at the end of a patch, or a line of text that is not a hunk line. A line with a
/// space, a `+` or a `-` at the start is not one of them.
fn may_follow_a_hunk(line: &[u8]) -> bool {
    // An empty line is text here, unlike in a hunk, where it is a line with a space.
    line.starts_with(b"--- ") || line == b"-- " || !matches!(line.first(), Some(b' ' | b'+' | b'-'))
}

/// The path of one side of a file, after `---` or `+++`. `/dev/null` is no path, and a tab after
/// the path starts text that means nothing.
fn side(text: &[u8], prefix: &[u8]) -> Result<Option<String>, String> {
    let head = text.split(|byte| *byte == b'\t').next().unwrap_or(&[]);
    if head == b"/dev/null" {
        return Ok(None);
    }
    let path = head
        .strip_prefix(prefix)
        .ok_or("the path does not start with a/ or b/")?;
    let path = std::str::from_utf8(path).map_err(|_| "the path is not UTF-8")?;
    if !clear_form(path) {
        return Err("the path is not in the form of a path in the folder".to_string());
    }
    Ok(Some(path.to_string()))
}

/// Reads the hunk whose header is the line `at`, and gives it with the index of the line after it.
/// The hunk has as many lines as its counts say, then any `\` lines that belong to it.
fn read_hunk<'a>(
    lines: &[&'a [u8]],
    at: usize,
    kind: Kind,
    prev: Option<&Hunk<'a>>,
) -> Result<(Hunk<'a>, usize), Wrong> {
    let line = at + 1;
    let (old_first, old_count, new_count) =
        header(lines[at]).ok_or_else(|| Wrong::at(line, "the line is not a hunk header"))?;
    if old_count == 0 && new_count == 0 {
        return Err(Wrong::at(line, "both counts of the hunk are 0"));
    }
    if old_count > 0 && old_first == 0 {
        return Err(Wrong::at(line, "the first old line of the hunk is 0"));
    }
    match kind {
        Kind::New if (old_first, old_count) != (0, 0) => {
            return Err(Wrong::at(line, "a new file has old lines"));
        }
        Kind::Removed if new_count != 0 => {
            return Err(Wrong::at(line, "a removed file has new lines"));
        }
        _ => {}
    }
    if let Some(prev) = prev {
        // A hunk with no old line is after the line before it, so it may follow the last old line of
        // the hunk before it. Two hunks on one old line are not allowed.
        let after = old_first > prev.end() || (old_first == prev.end() && old_count == 0);
        if !after {
            return Err(Wrong::at(
                line,
                "the hunks are not in the order of their old lines",
            ));
        }
    }
    let mut body = Vec::new();
    let mut old_left = old_count;
    let mut new_left = new_count;
    let mut at = at + 1;
    while old_left > 0 || new_left > 0 {
        let Some(&text) = lines.get(at) else {
            return Err(Wrong::at(lines.len() + 1, "the diff ends inside a hunk"));
        };
        let number = at + 1;
        let (sign, rest) = match text.first().copied() {
            Some(b'\\') => {
                if body.is_empty() {
                    return Err(Wrong::at(number, "a hunk starts with a line that is \\"));
                }
                at += 1;
                continue;
            }
            None => (Sign::Same, &text[..0]),
            Some(b' ') => (Sign::Same, &text[1..]),
            Some(b'-') => (Sign::Old, &text[1..]),
            Some(b'+') => (Sign::New, &text[1..]),
            Some(_) => {
                return Err(Wrong::at(
                    number,
                    "a line of a hunk does not start with a space, - or +",
                ));
            }
        };
        let fits = match sign {
            Sign::Same => old_left > 0 && new_left > 0,
            Sign::Old => old_left > 0,
            Sign::New => new_left > 0,
        };
        if !fits {
            return Err(Wrong::at(
                number,
                "the hunk has more lines than its counts say",
            ));
        }
        if sign != Sign::New {
            old_left -= 1;
        }
        if sign != Sign::Old {
            new_left -= 1;
        }
        body.push(Body {
            line: number,
            sign,
            text: rest,
        });
        at += 1;
    }
    while lines
        .get(at)
        .is_some_and(|line| line.first() == Some(&b'\\'))
    {
        at += 1;
    }
    let hunk = Hunk {
        line,
        old_first,
        old_count,
        body,
    };
    Ok((hunk, at))
}

/// Reads a hunk header `@@ -<first>,<count> +<first>,<count> @@`, where a count without `,` is 1 and
/// a text after the `@@` is allowed after a space. It gives the first and the count of the old
/// lines, and the count of the new lines.
fn header(line: &[u8]) -> Option<(u64, u64, u64)> {
    let rest = line.strip_prefix(b"@@ -")?;
    let (old_first, rest) = number(rest)?;
    let (old_count, rest) = count(rest)?;
    let rest = rest.strip_prefix(b" +")?;
    let (_, rest) = number(rest)?;
    let (new_count, rest) = count(rest)?;
    let rest = rest.strip_prefix(b" @@")?;
    (rest.is_empty() || rest.starts_with(b" ")).then_some((old_first, old_count, new_count))
}

/// A count of a header: `,<number>`, or 1 when there is no comma.
fn count(text: &[u8]) -> Option<(u64, &[u8])> {
    match text.strip_prefix(b",") {
        Some(after) => number(after),
        None => Some((1, text)),
    }
}

/// A number of a header: 0, or digits with no 0 at the start and at most 18 digits. It gives the
/// number and the text after it.
fn number(text: &[u8]) -> Option<(u64, &[u8])> {
    let len = text.iter().take_while(|byte| byte.is_ascii_digit()).count();
    let digits = &text[..len];
    if len == 0 || len > 18 || (digits[0] == b'0' && len > 1) {
        return None;
    }
    let value = digits
        .iter()
        .fold(0u64, |value, byte| value * 10 + u64::from(byte - b'0'));
    Some((value, &text[len..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_header_has_counts_that_default_to_one_and_no_0_before_a_number() {
        assert_eq!(header(b"@@ -2 +3,0 @@"), Some((2, 1, 0)));
        assert_eq!(header(b"@@ -0,0 +1,2 @@ fn x()"), Some((0, 0, 2)));
        assert_eq!(header(b"@@ -01 +1 @@"), None);
        assert_eq!(header(b"@@ -1,1 +1,1 @@x"), None);
        assert_eq!(header(b"@@ -1,1 +1,1@@"), None);
        let nineteen = format!("@@ -{} +1 @@", "9".repeat(19));
        assert_eq!(header(nineteen.as_bytes()), None);
        let eighteen = format!("@@ -{} +1 @@", "9".repeat(18));
        assert!(header(eighteen.as_bytes()).is_some());
    }

    #[test]
    fn the_lines_of_a_text_drop_the_last_line_end_and_one_return() {
        assert!(lines_of(b"").is_empty());
        assert_eq!(lines_of(b"a\r\nb"), [b"a".as_slice(), b"b".as_slice()]);
        assert_eq!(lines_of(b"a\n\n"), [b"a".as_slice(), b"".as_slice()]);
        assert_eq!(lines_of(b"a\r\r\n"), [b"a\r".as_slice()]);
    }

    #[test]
    fn a_line_of_sql_with_dashes_is_a_removed_line_and_not_a_new_file() {
        // `--- a/` inside a hunk is a line that the change removes, because the counts say so.
        let diff = b"--- a/q.sql\n+++ b/q.sql\n@@ -1,2 +1,1 @@\n--- a/x\n-select 1;\n+select 2;\n";
        let files = read(diff).ok().unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].hunks[0].body[0].sign, Sign::Old);
        assert_eq!(files[0].hunks[0].body[0].text, b"-- a/x");
    }

    #[test]
    fn a_blank_line_in_a_hunk_is_a_line_on_both_sides() {
        let diff = b"--- a/a.txt\n+++ b/a.txt\n@@ -1,3 +1,3 @@\n x\n\n-y\n+z\n";
        let files = read(diff).ok().unwrap();
        let body = &files[0].hunks[0].body;
        assert_eq!(body[1].sign, Sign::Same);
        assert_eq!(body[1].text, b"");
    }

    #[test]
    fn a_mark_after_the_last_line_of_a_hunk_belongs_to_that_hunk() {
        // The mark after `+b` is part of the first hunk. Without it, the next hunk would follow a
        // line of text, and chips would refuse the diff.
        let diff = b"--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-a\n+b\n\\ No newline at end of file\n@@ -5 +5 @@\n-c\n+d\n";
        let files = read(diff).ok().unwrap();
        assert_eq!(files[0].hunks.len(), 2);
        assert_eq!(files[0].hunks[0].body.len(), 2);
    }

    #[test]
    fn a_second_copy_of_a_changed_file_is_wrong_at_its_first_line_whatever_follows() {
        // The second `--- ` of a.txt is line 6, and each line after it is wrong in another way.
        let first = "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-a\n+b\n";
        for tail in [
            "",
            "text\n",
            "+++ b/a.txt\n",
            "+++ b/\n",
            "+++ b/other.txt\n@@ -1 +1 @@\n-a\n+b\n",
        ] {
            let diff = format!("{first}--- a/a.txt\n{tail}");
            let wrong = read(diff.as_bytes()).err().unwrap();
            assert_eq!(wrong.line, 6, "{tail:?}: {}", wrong.reason);
        }
    }

    #[test]
    fn a_second_copy_of_a_new_file_is_wrong_at_its_plus_line() {
        // A new file has its path on the `+++ ` line, so that is the line that is wrong.
        let first = "--- /dev/null\n+++ b/n.txt\n@@ -0,0 +1 @@\n+x\n";
        let diff = format!("{first}--- /dev/null\n+++ b/\n");
        assert_eq!(read(diff.as_bytes()).err().unwrap().line, 6);
    }

    #[test]
    fn a_byte_order_mark_and_one_return_at_each_line_end_do_not_count() {
        let diff = b"\xEF\xBB\xBF--- a/a.txt\r\n+++ b/a.txt\r\n@@ -1 +1 @@\r\n-a\r\n+b\r\n";
        let files = read(diff).ok().unwrap();
        assert_eq!(files[0].path, "a.txt");
        assert_eq!(files[0].hunks[0].body[0].text, b"a");
    }
}
