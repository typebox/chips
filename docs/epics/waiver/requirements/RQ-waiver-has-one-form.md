---
id: RQ-waiver-has-one-form
title: A Waiver Has One Form
---
A waiver has exactly these five lines, in this order:

```text
waiver: 1
requirement: <the id of the requirement>
requirement-sha256: <the fingerprint of the requirement>
reason: <the reason>
last-date: <a date>
```

Each line is a name, a colon, one space, the value and one `\n`. The id and the fingerprint have the
same form as in a receipt. The reason has the same limits as the title in [YAML Reads the Same
Header](../../requirement/requirements/RQ-yaml-reads-the-same-header.md). So it cannot be empty, and
it cannot start with `-` or `[`. The file is UTF-8 and has at most 1 MiB.

A file with another form is no waiver, and chips refuses it. The line on standard error starts with
the path, `:`, the number of the first wrong line, `:` and a space. A line that is missing has the
number that it must have, and text after the fifth line has the number 6. When the file is too large
or is not UTF-8, there is no number: the line starts with the path, `:` and a space.
