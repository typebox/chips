---
id: RQ-full-gate-has-no-answer-for-unclear-files
title: The Full Gate Has No Answer for Unclear Files
---
chips refuses each file that `chips gate-with-waivers` refuses, and each file in `chips.debts` that
breaks the rules for that folder. It also refuses each folder that [this build does not
know](RQ-full-gate-refuses-a-folder-it-does-not-know.md).

When `chips find <folder>` has no list, chips gives the same messages, ends with 3 and says nothing
more. When it refuses one or more other files or folders, it ends with 3 too. Standard error then
has exactly one line for each of them. The lines come in this order: the lock, the waivers, the
debts, the other gate questions in the build, the folders that this build does not know, `<build>`,
`<signers>`. In each group the lines are in the order of the bytes of their paths. Only another gate
question can have an order of its own. There is no line for a finding.
