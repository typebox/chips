---
id: RQ-words-names-each-wrong-word
title: Words Names Each Wrong Word
---
`chips words <folder>` looks for the words that the dictionary does not want. It looks in each
requirement, each decision and each lens below `docs`.

When there is no such word, chips ends with 0 and prints two lines, `documents: <n>` and
`terms: <n>`. They say how many documents and how many terms it read.

When there is one or more, chips ends with 1 and standard output is empty. Standard error has one
line for each place, and no other line:

`<path>:<line>: <wrong word>: write <term>`

`<line>` is the line where the word starts, and the first line of the file is 1. `<wrong word>` and
`<term>` have the letters that the dictionary has. The lines are in the order of the bytes of the
paths, and then in the order of the text.
