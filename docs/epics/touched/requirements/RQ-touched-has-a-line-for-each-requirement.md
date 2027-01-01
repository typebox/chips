---
id: RQ-touched-has-a-line-for-each-requirement
title: Each Requirement Has a Line in the Answer
---
The answer has one line for each requirement, in the order of `chips find`. It has the id, two
spaces and one or more words, with one space between them. chips then ends with 0. These are the
words, in this order:

- `document`: the diff has the document of the requirement.
- `test`: the diff has a file with a test that has the tag of the requirement. The line does not
  matter.
- One word for the trace, when there is something to say. With a current trace, it is `code` or
  `file`: [the change touches a line that the tests
  ran](RQ-touched-counts-the-lines-that-change.md), or only such a file. Without one, it is
  [`missing` or `old`](RQ-touched-names-what-nobody-knows.md).
- `untouched`: there is no other word.

`chips find` and the tests are about `<folder>`. So a new document or a new test in the diff is not
in the answer.
