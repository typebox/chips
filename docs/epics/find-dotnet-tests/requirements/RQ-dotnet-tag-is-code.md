---
id: RQ-dotnet-tag-is-code
title: A .NET Tag Is Code
---
chips reads a file from the first character to the last one, as C# does. These parts are not code,
and nothing in them is a tag:

- A comment from `//` to the end of the line.
- A comment from `/*` to the next `*/`. Such a comment has no others in it.
- A line with `#` as its first character that is not whitespace, such as `#region Bob's door`. It
  goes to the end of the line.
- A character: from `'` to the next `'`. In it, a `\` and the character after it are a pair. It must
  end on its line.
- A string. [A .NET String Can Hold Code](RQ-dotnet-string-can-hold-code.md) has the rules for it.

The part that starts first counts. So a `#` in a comment starts no such line, and a `'` in such a
line starts no character.

These characters end a line here: `\n`, `\r`, U+0085, U+2028 and U+2029. But a line number counts
only the `\n` before it.

A word is a group of letters, digits, `_` and all characters from U+0080 on that are not whitespace.
A word can have `@` before it, and then it is another word: `@class` is not `class`. Whitespace is
all that Unicode calls whitespace, such as a space, a tab, U+00A0 and the characters that end a
line. Whitespace, comments and lines with `#` can be between all parts of a tag.
