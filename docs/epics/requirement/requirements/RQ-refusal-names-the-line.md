---
id: RQ-refusal-names-the-line
title: A Refusal Names the Line
---
chips reads the header from the top and stops at the first line that is wrong. The message on
standard error then has `<file>:<line>:`, a space and a reason. `<file>` is the name as typed. The
first line has the number 1. A second id or title is wrong on its own line, and so is the empty
first line of an empty file. When no line is wrong but something is missing, the message has
`<file>:`, a space and a reason, with no line number.

chips looks at the size and at the UTF-8 of the full file before it reads a line. When one of them
is wrong, the message has no line number either.
