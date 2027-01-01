---
id: RQ-python-string-can-hold-code
title: A Python String Can Hold Code
---
A string can have code in it when the word directly before it is `f`, `t`, `fr`, `rf`, `tr` or `rt`,
in small or large letters. The code is in a **hole**:

- A hole starts with `{`. But `{{` is a pair and starts no hole.
- In a hole, comments and strings are the same as in other code, and such a string can have holes
  too. It can use the same quotes as the string around it. There can be line ends in a hole, also in
  a short string.
- A hole ends at the first `}` that is not inside `{` `}`, `(` `)` or `[` `]` in the hole. All after
  it is text again.
- The first `:` in the hole that is not inside such brackets starts the **format**. The format is
  text to the next `}`, and there the hole ends. Each `{` in the format starts a hole, also in `{{`.
  After that hole, the format goes on. A quote in the format does not end the string.

For the brackets in a hole, chips counts only how many are open. It does not compare their kinds,
and an end with no start does nothing.

In the text and in the format, a `\` and the character after it are a pair. But before a `{` or a
`}`, the `\` means nothing. So `\{` starts a hole.

The text of a short string, and a format in it, must end on its line. Only a `\` at the end of the
line lets it go on.

chips looks for no tag in a string, also not in a hole. When a part in a hole does not end, or when
a hole does not end, the full string does not end. Then the wrong line is the one where the outer
string starts.
