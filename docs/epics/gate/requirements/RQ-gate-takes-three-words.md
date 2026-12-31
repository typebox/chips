---
id: RQ-gate-takes-three-words
title: The Gate Takes Three Words
---
`chips gate` takes a folder, a build and a list of signers, in this order. `<folder>` is as for
`chips find`. `<build>` and `<signers>` are names of files, and they can be outside `<folder>`. With
another number of words it is a wrong command line. Then it ends with 2, and standard error shows
`chips gate <folder> <build> <signers>`.

`chips gate --help` is the only other command line. It shows the same line on standard output and
ends with 0. When `--help` is one of the three words, it is a name like each other name.
