---
id: RQ-check-trace-takes-two-words
title: The Check Takes a Folder and a Trace
---
`chips check-trace <folder> <trace>` says if a trace is current. With another number of words it is
a wrong command line. Then it ends with 2, and standard error shows
`chips check-trace <folder> <trace>`.

`chips check-trace --help` is the only other command line. It shows the usage on standard output and
ends with 0. When `--help` is one of the two words, it has no special meaning.
