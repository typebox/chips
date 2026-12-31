---
id: RQ-words-has-no-answer-for-unclear-files
title: Words Has No Answer for Unclear Files
---
`chips find <folder>` comes first. When it has no list, chips gives the same messages, ends with 3
and says nothing more.

Then chips reads the dictionary and the documents. It refuses a document that is not in UTF-8, that
has more than 1 MiB, or that it cannot read. When `docs/dictionary` has no file with the name of a
term directly in it, chips refuses `docs/dictionary`.

When it refuses one or more, there is no answer and chips ends with 3. Standard error has exactly
one line for each, in the order of the bytes of the paths. It starts with the path. After it come
`:`, a space and a reason, or `:<line>:`, a space and a reason when one line is wrong. There is no
line for a wrong word.
