---
id: RQ-trace-refuses-an-unclear-report
title: Trace Refuses an Unclear Report
---
`<report>` is a coverage report in the form LCOV. Each record starts with `SF:<path>` and ends with
`end_of_record`. chips refuses the report for each of these reasons, and names the first wrong line:

- A record starts in another record.
- A `DA` or an `end_of_record` is not in a record.
- The path after `SF:` is empty.
- A `DA` does not have a line and a count, with a comma between them. Both have only digits, and the
  line is not 0. Text after a second comma means nothing.

For these reasons there is no line to name:

- The last record has no end, or there is no record at all.
- chips cannot read the report, it is not UTF-8, or it is larger than 64 MiB.

One `\r` at the end of a line means nothing, and so does one U+FEFF at the start of the report.
chips looks at the form of the full report first, and only then at [the
files](RQ-trace-needs-files-in-the-folder.md).

When chips refuses the report, there is no trace, and chips ends with 3. Standard error has one
line. It starts with `<report>`, as it is on the command line, then `:<line>:`, a space and a
reason. With no line to name, it is `:`, a space and a reason.
