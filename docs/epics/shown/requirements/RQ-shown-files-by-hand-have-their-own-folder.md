---
id: RQ-shown-files-by-hand-have-their-own-folder
title: Files by Hand Have Their Own Folder
---
The files by hand are in the folder `chips.byhand` in `<folder>`. The one for a requirement is
`chips.byhand/<id>.txt`. So a requirement has at most one.

The rules for this folder, its name and the names in it are [those for the
debts](../../debt/requirements/RQ-debts-have-their-own-folder.md). Read `chips.byhand` for
`chips.debts`, and a file by hand for a debt. So chips refuses:

- a file for a requirement that is not in the list
- a file for another id than that of its name
- each `.txt.sig`, because nobody signs a file by hand

For each thing that chips refuses, there is one line, which starts with its path. chips does not
open a file for a requirement that is not in the list, so its line has no number. The lines are in
the order of the bytes of the paths. When there is no such folder, there is no file by hand, and
that is no error.
