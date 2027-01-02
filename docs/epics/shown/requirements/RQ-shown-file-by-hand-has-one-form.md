---
id: RQ-shown-file-by-hand-has-one-form
title: A File by Hand Has One Form
---
A **file by hand** says how a person shows a requirement without a test. It has exactly these three
lines, in this order:

```text
by-hand: 1
requirement: <the id of the requirement>
how: <how a person shows it>
```

Each line is a name, a colon, one space, the value and one `\n`. The id has the same form as in a
receipt. The text after `how: ` has the same limits as [what a debt
owes](../../debt/requirements/RQ-debt-has-one-form.md). So it is on one line, it is not empty, and
it cannot start with `-` or `[`. The file is UTF-8 and has at most 1 MiB.

chips refuses a file with another form. The line on standard error starts with the path, `:`, the
number of the first wrong line, `:` and a space. A line that is missing has the number that it must
have, and text after the third line has the number 4. When the file is too large or is not UTF-8,
there is no number: the line starts with the path, `:` and a space.
