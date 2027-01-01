---
id: RQ-approval-takes-a-folder-and-an-id
title: The Command Takes a Folder and an Id
---
`chips approval <folder> <id>` prints the text of an approval. With another number of words it is a
wrong command line. Then it ends with 2, and standard error shows `chips approval <folder> <id>`.

When `<id>` does not have [the form of an
id](../../requirement/requirements/RQ-requirement-id-has-one-form.md), chips reads no file and ends
with 2. Standard error then has one line, which starts with `id: `.

`chips approval --help` is the only other command line. It shows the usage on standard output and
ends with 0. When `--help` is one of the two words, it has no special meaning.
