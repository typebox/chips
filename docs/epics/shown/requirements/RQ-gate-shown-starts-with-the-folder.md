---
id: RQ-gate-shown-starts-with-the-folder
title: The Folder Starts the Question
---
When `<folder>` has a folder `chips.byhand`, `chips full-gate` asks one more question about each
requirement. Is there a test with its tag, or a [file by
hand](RQ-shown-files-by-hand-have-their-own-folder.md)? Then the full gate says yes only when each
requirement has one or the other. This is also true when the folder is empty, or when it has only
names that start with a dot.

A link, a file, or a name with a capital in place of `chips.byhand` also starts the question. Then
[there is no answer](RQ-gate-shown-needs-clear-files.md).

When `<folder>` has no such name, the full gate does not ask this question. Then it gives the answer
of day 20, byte for byte.
