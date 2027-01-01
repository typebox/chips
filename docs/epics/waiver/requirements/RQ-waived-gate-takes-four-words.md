---
id: RQ-waived-gate-takes-four-words
title: The Gate With Waivers Takes Four Words
---
`chips gate-with-waivers` takes a folder, a build, a list of signers and a date, in this order. The
first three are as for `chips gate`. With another number of words it is a wrong command line. Then
it ends with 2, and standard error shows
`chips gate-with-waivers <folder> <build> <signers> <today>`.

chips looks at `<today>` before it reads a file. When it is not [a date in the
calendar](RQ-date-is-in-the-calendar.md), chips ends with 2. Standard error then has one line, which
starts with `today: `.

`chips gate-with-waivers --help` is the only other command line. It shows the usage on standard
output and ends with 0. When `--help` is one of the four words, it has no special meaning.
