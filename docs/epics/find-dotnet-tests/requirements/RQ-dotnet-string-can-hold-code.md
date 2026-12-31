---
id: RQ-dotnet-string-can-hold-code
title: A .NET String Can Hold Code
---
A string is one of these, and it ends as the table says:

| It starts with | Its name here | It ends |
|---|---|---|
| `"` | plain | at the next `"`. In it, a `\` and the character after it are a pair. It must end on its line. |
| `@"` | verbatim | at the next `"`. In it, `""` is a pair, and a `\` means nothing. |
| three `"` or more | raw | at the next group of at least as many `"`. The full group belongs to the string. |

A plain string with `$` before it can have code in it, and so can a verbatim one with `$@` or `@$`
before its `"`. A raw string can have one `$` or more before it. The code is in a **hole**:

- In a plain or a verbatim string with a `$`, a hole starts with `{`. But `{{` is a pair and starts
  no hole.
- In a raw string with some `$`, a hole starts with a group of at least as many `{`. The full group
  belongs to the start. A smaller group is text.
- In a hole, comments, characters and strings are the same as in other code, and such a string can
  have holes too. A `#` starts no line there.
- A hole ends at the first `}` that is not inside `{` `}`, `(` `)` or `[` `]` in the hole. All after
  it is text again, also more `}`.
- The first `:` in the hole that is not inside such brackets starts the **format**. The format is
  text to the next `}`, and there the hole ends. In a plain string, a `\` and the character after it
  are a pair here too, and the format must end on its line.

After the hole, the string goes on. In a hole of a plain string there can be line ends, but not in
its other text.

chips looks for no tag in a string, also not in a hole. When a part in a hole does not end, or when
a hole does not end, the full string does not end. Then the wrong line is the one where the outer
string starts.
