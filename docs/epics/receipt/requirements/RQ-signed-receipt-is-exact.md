---
id: RQ-signed-receipt-is-exact
title: Only an Exact Receipt Counts
---
chips accepts a file as a receipt only when `chips receipt` can print exactly these bytes. So it has
the line `receipt: 1` and then six lines of evidence with the verdict `pass`. Each line ends with
`\n`, and nothing comes after the seventh line. This is so also when a good signature is there for
the file.

The receipt is in UTF-8, and it has at most 1 MiB and 11 bytes. With other content there is no
answer, and chips ends with 3. Standard error then has `<file>:<line>:`, a space and a reason.
`<file>` is the name as typed, and `<line>` is the number of the first wrong line. A missing line is
wrong at the number that it must have, and text after the seventh line has the number 8. When the
file is not UTF-8 or is too large, standard error has `<file>:`, a space and a reason, and no line
number.
