---
id: RQ-tests-names-each-wrong-file
title: Tests Names Each Wrong File
---
`chips find <folder>` comes first. When it has no list, chips gives the same messages, ends with 3
and says nothing about `features`.

When chips refuses one or more files below `features`, there is no list and chips ends with 3. For
each such file, standard error has one line that starts with its path. After it come `:<line>:`, a
space and a reason, with the number of the first wrong line. When there is no line to name, `:`, a
space and a reason come after the path. The lines are in the order of the bytes of the paths.

chips also refuses `features`, or a folder below it, when it cannot read that folder.
