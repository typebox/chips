---
id: RQ-dotnet-compiler-reads-the-same-tags
title: The .NET Compiler Reads the Same Tags
---
Roslyn is the compiler of C#. When it finds no mistake in the form of a file and chips does not
refuse the file, both see the same tags. The tags are on the same tests, on the same lines. This
does not count for:

- a file with `#if`
- a name with `@` before it, with `\u` in it, or with a character that has no width
- a tag in a hole of a string
- a tag on something that is not a method, such as a parameter or a name in an `enum`

The lines are the same when each line ends with `\n`. The name of the test must also be the last
word before its first `(`.

**Check:** By hand. The judge compares them on random files, and on code that other people wrote.
