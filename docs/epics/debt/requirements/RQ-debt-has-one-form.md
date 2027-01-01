---
id: RQ-debt-has-one-form
title: A Debt Has One Form
---
A debt has exactly these four lines, in this order:

```text
debt: 1
requirement: <the id of the requirement>
owed: <what is owed>
due-date: <a date>
```

Each line is a name, a colon, one space, the value and one `\n`. The id has the same form as in a
receipt. What is owed has the same limits as the reason in [A Waiver Has One
Form](../../waiver/requirements/RQ-waiver-has-one-form.md). The due date is [a date in the
calendar](../../waiver/requirements/RQ-date-is-in-the-calendar.md). The file is UTF-8 and has at
most 1 MiB.

A file with another form is no debt, and chips refuses it. The line on standard error is as for a
waiver with another form: the first wrong line has its number. Text after the fourth line has the
number 5.
