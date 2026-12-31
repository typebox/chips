---
id: RQ-tests-lists-each-requirement
title: Tests Lists Each Requirement
---
`chips tests <folder>` prints one line for each requirement in the list of `chips find <folder>` and
each scenario that has its tag. Then it ends with 0. The line is the id, two spaces, the path of the
file, `:`, a line number and a `\n`. The number is that of the line with the keyword of the
scenario. The path starts with `features/` and has `/` between its parts, also on Windows.

A requirement with no scenario has one line, with only its id and a `\n`. The lines are in the order
of the bytes of the ids, then of the paths, and then of the line numbers as numbers.
