---
id: RQ-python-tests-lists-each-requirement
title: Python Tests Lists Each Requirement
---
`chips python-tests <folder>` prints one line for each requirement in the list of
`chips find <folder>` and each test in Python that has its tag. Then it ends with 0. The line is the
id, two spaces, the path of the file, `:`, a line number and a `\n`. The number is that of the line
with the first word of the function, which is `def` or `async`. The path starts at `<folder>` and
has `/` between its parts, also on Windows.

A requirement with no such test has one line, with only its id and a `\n`. The lines are in the
order of the bytes of the ids, then of the paths, and then of the line numbers as numbers. No line
comes two times.
