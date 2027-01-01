---
id: RQ-python-tag-is-code
title: A Python Tag Is Code
---
chips reads a file from the first character to the last one, as Python does. These parts are not
code, and nothing in them is a tag:

- A comment from `#` to the end of the line.
- A short string: from `"` to the next `"`, or from `'` to the next `'`. It must end on its line.
- A long string: from `"""` to the next `"""`, or from `'''` to the next `'''`. It can have line
  ends in it.

Three `"` or three `'` always start a long string. In each string, a `\` and the character after it
are a pair, also when that character is a line end. Here `\r\n` counts as one character. So a short
string can go on after a `\` at the end of a line. The pair counts in a raw string such as `r"\""`
too.

The part that starts first counts. So a `#` in a string starts no comment, and a `"` in a comment
starts no string. [A Python String Can Hold Code](RQ-python-string-can-hold-code.md) has more rules
for a string with an `f` or a `t` before it.

A `\n` or a `\r` ends a line, and a `\r\n` is one end. But a line number counts only the `\n` before
it.

A word is a group of letters, digits, `_` and all characters from U+0080 on. Whitespace is a space,
a tab and U+000C. Whitespace and comments can be between all parts of a tag, and so can line ends in
its `(` `)`.
