---
id: RQ-python-statement-has-its-space
title: A Python Statement Has Its Space
---
Code is a list of **statements**. A statement ends at the end of its line, with two exceptions:

- A line end in `(` `)`, `[` `]` or `{` `}` does not end it.
- A `\` directly before a line end joins the two lines.

A line with only whitespace or a comment is no statement, also after a line with only a `\`. chips
does not look at a `;`, so all code up to the line end is one statement.

The **indentation** of a statement is the width of the whitespace before it, on the line where it
starts. A space adds 1. A tab goes on to the next number that 8 divides. A U+000C sets the width
back to 0. When there is only a `\` after this whitespace, the statement goes on in the next line.
Then the first of these lines with a width that is not 0 gives the indentation.

Each statement can be **in** others. To find them, go up from the statement, one statement at a
time. Take the first statement with a smaller indentation. From there, go up to the next one with an
indentation that is smaller again, and so on.

For the brackets, chips counts only how many are open. It does not compare their kinds, and an end
with no start does nothing. When a bracket is still open at the end of the file, the file is wrong.
The wrong line is the one of the first bracket that is still open.
