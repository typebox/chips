---
id: RQ-gate-shown-needs-clear-files
title: Unclear Tests and Files by Hand Mean No Answer
---
The [question is there](RQ-gate-shown-starts-with-the-folder.md). Then the full gate refuses these
things too, and it ends with 3:

- each test file and each folder of tests that [`chips approval`
  refuses](../../approval/requirements/RQ-approval-has-no-answer-for-unclear-files.md)
- each thing that [the rules for the files by hand](RQ-shown-files-by-hand-have-their-own-folder.md)
  refuse

Standard error has exactly one line for each thing that the full gate refuses. The lines come in
this order:

1. the lock, the waivers and the debts
2. the folder `chips.approvals`
3. the tests
4. the folder `chips.byhand`
5. the folders that this build does not know, `<build>` and `<signers>`

The full gate asks about the tests when `<folder>` has `chips.approvals`, `chips.byhand`, or both.
With both, each line for a test is still there only one time. Inside the groups 3 and 4, the lines
are in the order of `chips approval` and of `chips shown`. Each line starts as it does there: the
path, the number of the line if it has one, `:` and a space. The reason after that is free.

`chips shown` stops at the tests when one of them is unclear. The full gate does not stop there, so
it names the wrong files by hand too. There is no line for a finding. When `chips find <folder>` has
no list, its lines are the only ones.
