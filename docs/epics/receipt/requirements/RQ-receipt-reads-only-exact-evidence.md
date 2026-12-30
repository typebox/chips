---
id: RQ-receipt-reads-only-exact-evidence
title: A Receipt Reads Only Exact Evidence
---
chips accepts a file as evidence only when `chips evidence` can print exactly these bytes. So there
are six lines in one order, with the limits that day 5 gives for each value. A fingerprint has 64
characters from `0` to `9` and `a` to `f`. Each line ends with `\n`, and nothing comes after the
sixth line.

The file is in UTF-8 and has at most 1 MiB. With another file there is no answer, and chips ends
with 3. Standard error then has `<file>:<line>:`, a space and a reason. `<file>` is the name as
typed, and `<line>` is the number of the first wrong line. A missing line is wrong at the number
that it must have, and text after the sixth line has the number 7. When the file is not UTF-8 or is
too large, standard error has `<file>:`, a space and a reason, and no line number.
