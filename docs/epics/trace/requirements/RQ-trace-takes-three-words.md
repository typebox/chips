---
id: RQ-trace-takes-three-words
title: The Command Takes a Folder, an Id and a Report
---
`chips trace <folder> <id> <report>` prints the trace of one requirement and ends with 0. With
another number of words it is a wrong command line. Then it ends with 2, and standard error shows
`chips trace <folder> <id> <report>`.

When `<id>` does not have [the form of an
id](../../requirement/requirements/RQ-requirement-id-has-one-form.md), chips reads no file and ends
with 2. Standard error then has one line, which starts with `id: `.

`chips trace --help` is the only other command line. It shows the usage on standard output and ends
with 0. When `--help` is one of the three words, it has no special meaning.
