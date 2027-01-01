---
id: RQ-graph-takes-four-words
title: The Graph Takes a Folder, the Traces, a File and a Line
---
`chips graph <folder> <traces> <file> <line>` says which requirements are behind one line of a file.
`<traces>` is a folder with traces. With another number of words it is a wrong command line. Then it
ends with 2, and standard error shows `chips graph <folder> <traces> <file> <line>`.

`<line>` is a number from 1, with no 0 before it and at most 18 digits. When it is not, chips reads
no file and ends with 2. Standard error then has one line, which starts with `line: `.

`chips graph --help` is the only other command line. It shows the usage on standard output and ends
with 0. When `--help` is one of the four words, it has no special meaning.
