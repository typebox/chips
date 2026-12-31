---
id: RQ-dotnet-tests-lists-each-requirement
title: .NET Tests Lists Each Requirement
---
`chips dotnet-tests <folder>` prints one line for each requirement in the list of
`chips find <folder>` and each test in C# that has its tag. Then it ends with 0. The line is the id,
two spaces, the path of the file, `:`, a line number and a `\n`. The number is that of the line with
the last word before the first `(` of the test, and this is almost always its name. The path starts
at `<folder>` and has `/` between its parts, also on Windows.

A requirement with no such test has one line, with only its id and a `\n`. The lines are in the
order of the bytes of the ids, then of the paths, and then of the line numbers as numbers. No line
comes two times.
