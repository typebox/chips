---
id: RQ-check-has-no-answer-for-unclear-files
title: Check Has No Answer for Unclear Files
---
`chips check` accepts a requirement only in the form that `chips read` accepts. It accepts a
receipt, a signature and a list only in the form that `chips verify-receipt` accepts. The build can
be any regular file.

When one of the five has a wrong form, or when chips cannot read it, there is no answer, and chips
ends with 3. This is so also when another part is a clear no. Standard error names at least one such
file. When it names a file for a wrong line, it has `<file>:<line>:`, a space and a reason. This is
so for the requirement and the receipt, and `<file>` is the name as typed.
