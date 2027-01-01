---
id: RQ-trace-has-one-form
title: A Trace Has One Form
---
A trace starts with these three lines:

```text
trace: 1
requirement: <the id of the requirement>
tests-sha256: <the fingerprint of its tests>
```

Then it has three lines for each file, and one file or more:

```text
file: <the path of the file in the folder>
file-sha256: <the fingerprint of the file>
lines: <the lines that ran>
```

Each line is a name, a colon, one space, the value and one `\n`. The id and the fingerprints have
the same form as in a receipt. `tests-sha256` is [that of an
approval](../../approval/requirements/RQ-approval-counts-each-file-with-a-test.md). Nothing else is
in the trace.

- A path has `/` between its parts on each computer. The files are in the order of the bytes of
  their paths, and each one is there one time.
- The lines are numbers from 1, from small to large, with one space between them. Two or more lines
  that follow each other are one part: the first number, `-` and the last number. An example is
  `4-6 9`.
