---
id: RQ-waived-gate-has-no-answer-for-unclear-files
title: The Gate With Waivers Has No Answer for Unclear Files
---
chips refuses each file that `chips gate` refuses. It also refuses each file in `chips.waivers` that
breaks the rules for that folder or has not the form of a waiver. And it refuses each signature
there that has not the form for `chips verify`. It reads each signature that has its waiver next to
it, also when it refuses that waiver.

When `chips find <folder>` has no list, chips gives the same messages, ends with 3 and says nothing
more. When it refuses one or more other files, it ends with 3 too. Standard error then has exactly
one line for each of them, in the form of `chips gate`. First come the lines for the lock, then
those for the waivers, then `<build>`, and then `<signers>`. The lines for the waivers are in the
order of the bytes of their paths, such as `chips.waivers/RQ-one-door.txt`. There is no line for a
finding.
