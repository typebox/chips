---
id: RQ-verdicts-lists-each-requirement
title: Verdicts Lists Each Requirement
---
`chips verdicts <folder> <report>` prints one or more lines for each requirement in the list of
`chips tests <folder>`. Then it ends with 0, also when a verdict is `fail`. A line has one of these
three forms, with two spaces between its parts:

```text
<id>
<id>  pass
<id>  fail  <path>:<line>  <word>
```

A requirement with no test has the first form, and no verdict. A requirement with the verdict `pass`
has one line. A requirement with the verdict `fail` has one line for each test that did not pass,
and no line for the others. The path and the line number are those of `chips tests`, and the order
of the lines is the same too.
