//! The answer of `chips graph`: one object of JSON on one line. chips writes it in only this way,
//! so two answers can be compared byte for byte.

use chips_trace::TraceFile;
use std::io::{self, Write};

/// One requirement behind the line: its words of `because`, its tests, and the files of its trace
/// when the trace is current. `code` is `None` when there is no current trace.
pub struct Entry<'a> {
    /// The id of the requirement.
    pub id: &'a str,
    /// The reasons, in their order: `document`, `test` and `code`.
    pub because: Vec<&'static str>,
    /// The path of the document of the requirement.
    pub document: &'a str,
    /// The path and the line of each test of the requirement.
    pub tests: Vec<(&'a str, usize)>,
    /// Each file of the current trace, in the order of the trace.
    pub code: Option<&'a [TraceFile]>,
}

/// Writes the answer. `unknown` has the id and the word `why` of each requirement with no current
/// trace, and `requirements` the entries behind the line, in the order that they are given.
///
/// # Errors
///
/// The error of writing to `out`.
pub fn write(
    out: &mut dyn Write,
    file: &str,
    line: u64,
    unknown: &[(&str, &str)],
    requirements: &[Entry<'_>],
) -> io::Result<()> {
    out.write_all(b"{\"graph\":1,\"file\":")?;
    text(out, file)?;
    write!(out, ",\"line\":{line},\"unknown\":[")?;
    items(out, unknown, |out, (id, why)| {
        out.write_all(b"{\"id\":")?;
        text(out, id)?;
        out.write_all(b",\"why\":")?;
        text(out, why)?;
        out.write_all(b"}")
    })?;
    out.write_all(b"],\"requirements\":[")?;
    items(out, requirements, |out, req| {
        out.write_all(b"{\"id\":")?;
        text(out, req.id)?;
        out.write_all(b",\"because\":[")?;
        items(out, &req.because, |out, word| text(out, word))?;
        out.write_all(b"],\"document\":")?;
        text(out, req.document)?;
        out.write_all(b",\"tests\":[")?;
        items(out, &req.tests, |out, (path, line)| {
            out.write_all(b"{\"file\":")?;
            text(out, path)?;
            write!(out, ",\"line\":{line}}}")
        })?;
        out.write_all(b"],\"code\":")?;
        match req.code {
            None => out.write_all(b"null")?,
            Some(files) => {
                out.write_all(b"[")?;
                items(out, files, |out, file| {
                    out.write_all(b"{\"file\":")?;
                    text(out, &file.path)?;
                    out.write_all(b",\"lines\":[")?;
                    items(out, &file.lines, |out, (first, last)| {
                        write!(out, "[{first},{last}]")
                    })?;
                    out.write_all(b"]}")
                })?;
                out.write_all(b"]")?;
            }
        }
        out.write_all(b"}")
    })?;
    out.write_all(b"]}\n")
}

/// Writes each item, with a comma before each one after the first.
fn items<T>(
    out: &mut dyn Write,
    list: &[T],
    mut each: impl FnMut(&mut dyn Write, &T) -> io::Result<()>,
) -> io::Result<()> {
    for (i, item) in list.iter().enumerate() {
        if i > 0 {
            out.write_all(b",")?;
        }
        each(out, item)?;
    }
    Ok(())
}

/// Writes a string as JSON. `serde_json` gives the escapes, so `"` and `\` are written as they must
/// be, and each other character is written as it is.
fn text(out: &mut dyn Write, value: &str) -> io::Result<()> {
    serde_json::to_writer(&mut *out, value)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_with_no_current_trace_has_null_and_the_strings_are_escaped() {
        let tests = [("features/a\"b\\c.feature", 3)];
        let entries = [Entry {
            id: "RQ-one-door",
            because: vec!["test"],
            document: "docs/requirements/RQ-one-door.md",
            tests: tests.to_vec(),
            code: None,
        }];
        let mut out = Vec::new();
        write(
            &mut out,
            "src/door.rs",
            5,
            &[("RQ-back-door", "missing")],
            &entries,
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "{\"graph\":1,\"file\":\"src/door.rs\",\"line\":5,\"unknown\":[{\"id\":\"RQ-back-door\",\"why\":\"missing\"}],\"requirements\":[{\"id\":\"RQ-one-door\",\"because\":[\"test\"],\"document\":\"docs/requirements/RQ-one-door.md\",\"tests\":[{\"file\":\"features/a\\\"b\\\\c.feature\",\"line\":3}],\"code\":null}]}\n"
        );
    }

    #[test]
    fn a_nothing_behind_the_line_is_two_empty_lists_and_a_line_end() {
        let mut out = Vec::new();
        write(&mut out, "a", 1, &[], &[]).unwrap();
        assert_eq!(
            out,
            b"{\"graph\":1,\"file\":\"a\",\"line\":1,\"unknown\":[],\"requirements\":[]}\n"
        );
    }
}
