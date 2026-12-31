---
id: RQ-dotnet-constant-holds-an-id
title: A .NET Constant Holds an Id
---
chips finds the constants in each file that it reads for tests. A constant is written as `const`,
`string`, its name, `=`, a plain string, and then `;` or `,`. The string has no `$` before it and no
`\` in it. After the `,` can come the next name, its `=` and its string.

When something else comes after the `=`, such as `"RQ-" + "one"`, that constant has no clear string.
chips then takes no more names from this `const`, up to its `;`.

For a tag such as `[Requirement(Rq.OneDoor)]`, chips looks only at the last word, `OneDoor`. It
takes the constants with this name from all files. The tag is right when there is one or more, and
all of them have the same string. When there is none, when one has no clear string, or when two have
different strings, the tag is wrong. The wrong line is the one where the name of the tag starts.

chips takes no constants from a file that it cannot read, that is not in UTF-8 or is too large. It
also takes none from a file with a comment, a character or a string that does not end.
