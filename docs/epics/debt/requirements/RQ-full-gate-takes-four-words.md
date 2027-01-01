---
id: RQ-full-gate-takes-four-words
title: The Full Gate Takes Four Words
---
`chips full-gate` takes a folder, a build, a list of signers and a date, in this order, as
`chips gate-with-waivers` does. With another number of words it is a wrong command line. Then it
ends with 2, and standard error shows `chips full-gate <folder> <build> <signers> <today>`.

When `<today>` is not a date in the calendar, chips reads no file and ends with 2. Standard error
then has one line, which starts with `today: `.

`chips full-gate --help` is the only other command line. It shows the usage on standard output and
ends with 0. When `--help` is one of the four words, it has no special meaning.
