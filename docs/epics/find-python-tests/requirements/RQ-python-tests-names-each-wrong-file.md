---
id: RQ-python-tests-names-each-wrong-file
title: Python Tests Names Each Wrong File
---
`chips find <folder>` comes first. When it has no list, chips gives the same messages, ends with 3
and says nothing about the code.

When chips refuses one or more files, there is no list and chips ends with 3. For each such file,
standard error has one line that starts with its path. After it come `:<line>:`, a space and a
reason, with the number of the first wrong line. When there is no line to name, `:`, a space and a
reason come after the path. The lines are in the order of the bytes of the paths.

chips refuses a file that is not in UTF-8 or has more than 1 MiB, with no number of a line. A U+FEFF
at the start is not a part of the text.

A string that does not end is wrong on the line where it starts. Then chips gives this line, also
when a bracket or a tag before it is wrong. When each string ends and a bracket does not, chips
gives the line of that bracket, also when a tag before it is wrong.

chips also refuses one of the three folders, or a folder below it, when it cannot read that folder.
