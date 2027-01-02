---
id: RQ-shown-needs-clear-files
title: Shown Needs Clear Files
---
chips goes through these steps, and it stops at the first one that goes wrong. Then there is no
answer, and chips ends with 3.

1. **The requirements.** `chips find <folder>` has a list. When it has none, its lines are the
   lines.
2. **The tests.** None of the four commands that find tests refuses something. When one does, the
   lines are those of
   [`chips approval`](../../approval/requirements/RQ-approval-has-no-answer-for-unclear-files.md)
   for the tests. All four commands belong to this one step.
3. **The files by hand.** chips refuses nothing in the [folder of the files by
   hand](RQ-shown-files-by-hand-have-their-own-folder.md).

Standard error has the lines of this one step, and no other line. So chips names no requirement
[with neither a test nor a file](RQ-shown-names-each-requirement-with-neither.md) then.

In all three steps, a path in a line starts in `<folder>`, as in the older commands. `<folder>`
itself is not in it. Only a line about `<folder>` itself, such as "there is no requirement", starts
with `<folder>` as typed.
