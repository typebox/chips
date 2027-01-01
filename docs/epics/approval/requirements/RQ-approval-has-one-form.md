---
id: RQ-approval-has-one-form
title: An Approval Has One Form
---
An approval has exactly these four lines, in this order:

```text
approval: 1
requirement: <the id of the requirement>
requirement-sha256: <the fingerprint of the requirement>
tests-sha256: <the fingerprint of its tests>
```

Each line is a name, a colon, one space, the value and one `\n`. The id and the two fingerprints
have the same form as in a receipt. The file is UTF-8 and has at most 1 MiB. `chips approval` prints
exactly this text.

A file with another form is no approval, and chips refuses it. The line on standard error is as for
a waiver with another form: the first wrong line has its number. Text after the fourth line has the
number 5.
