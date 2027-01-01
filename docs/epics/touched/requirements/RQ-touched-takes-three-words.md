---
id: RQ-touched-takes-three-words
title: The Change Takes a Folder, the Traces and a Diff
---
`chips touched <folder> <traces> <diff>` says what a diff touches. `<traces>` is a folder with
traces, and `<diff>` is a file with the diff. With another number of words it is a wrong command
line. Then it ends with 2, and standard error shows `chips touched <folder> <traces> <diff>`.

`chips touched --help` is the only other command line. It shows the usage on standard output and
ends with 0. When `--help` is one of the three words, it has no special meaning.
