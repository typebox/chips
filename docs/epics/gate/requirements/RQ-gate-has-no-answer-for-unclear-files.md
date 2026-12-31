---
id: RQ-gate-has-no-answer-for-unclear-files
title: The Gate Has No Answer for Unclear Files
---
`chips find <folder>` comes first. When it has no list, chips gives the same messages, ends with 3
and says nothing more.

When there is a list, chips reads the full lock as `chips save` does, and it refuses the same files.
It refuses `<id>.txt.sig` and `<signers>` when they do not have the form that `chips verify-receipt`
accepts. It reads each signature that has its receipt next to it, also when it refuses that receipt.
It refuses a `<build>` that is not a regular file, and each file that it cannot read.

When it refuses one or more files, there is no answer and chips ends with 3. For each one, standard
error has exactly one line, and it starts with its path. After it come `:`, a space and a reason, or
`:<line>:`, a space and a reason when `chips verify-receipt` names a line. First come the lines for
the lock, in the order of the bytes of the paths. Then comes the line for `<build>`, and then the
line for `<signers>`, each with its name as typed. There is no line for a finding, and no other
line.
