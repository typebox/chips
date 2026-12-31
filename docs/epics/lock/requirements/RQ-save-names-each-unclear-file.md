---
id: RQ-save-names-each-unclear-file
title: Save Names Each Unclear File
---
When chips refuses a file, there is no answer and it ends with 3. `chips find <folder>` comes first:
when it has no list, chips gives the same messages and says nothing about the lock.

When there is a list, chips looks at each file in the lock and at `<receipt>`. For each one that it
refuses, standard error has a line that starts with its path, or with `<receipt>` as typed. After it
come `:`, a space and a reason, or `:<line>:`, a space and a reason when `chips verify-receipt`
names a line. The lines for the lock are in the order of the bytes of the paths, and the line for
`<receipt>` is the last. All this comes before the answer no.
