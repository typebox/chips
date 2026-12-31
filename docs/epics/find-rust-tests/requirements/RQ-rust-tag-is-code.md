---
id: RQ-rust-tag-is-code
title: A Rust Tag Is Code
---
chips reads a file from the first character to the last one, as Rust does. These parts are not code,
and nothing in them is a tag:

- A comment from `//` to the end of the line.
- A comment from `/*` to its `*/`. It can have other such comments in it, and each one needs its own
  `*/`.
- A string, from `"` to the next `"`. In it, a `\` and the character after it are a pair. So `\"`
  does not end the string.
- A raw string. It starts with `r`, `br` or `cr`, then no `#` or some, then `"`. It ends at the next
  `"` that has as many `#` after it. A `\` means nothing in it.
- A character: `'`, one character that is not `\`, and `'`. Or `'\`, one character, and all up to
  the next `'`. Each other `'` is code. It is the start of the word after it, as in the name `'a`,
  and `'fn` is not `fn`.

The part that starts first counts. A word is a group of letters, digits, `_` and all characters from
U+0080 on that are not whitespace. The `r`, `br` or `cr` of a raw string is a full word, and not the
end of a longer one. A word can have `r#` before it, and then it is another word: `r#fn` is not
`fn`.

Whitespace is a space, a tab and a line end. These characters are whitespace too: U+000B, U+000C,
U+000D, U+0085, U+200E, U+200F, U+2028 and U+2029. Whitespace and comments can be between all parts
of a tag. Only `\n` ends a line.
