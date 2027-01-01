---
id: RQ-check-trace-refuses-another-form
title: The Check Refuses Another Form
---
`chips check-trace` reads only a trace with [the form that `chips trace`
prints](RQ-trace-has-one-form.md). It refuses each other text, also when a person can understand it.
Examples are a file that is there two times, and files in another order. Others are `4 5` in place
of `4-5`, a number with a 0 before it, and a `\r` before a line end. A number has at most 18 digits.

Then there is no answer, and chips ends with 3. Standard error has one line, which starts with
`<trace>:<line>: `. The number is that of the first wrong line. For a line that is missing, it is
the number that the line must have.

When chips cannot read the trace, when it is not UTF-8 or when it is larger than 64 MiB, there is no
line to name. Then it starts with `<trace>: `.
