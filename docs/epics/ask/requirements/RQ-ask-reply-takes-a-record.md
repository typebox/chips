---
id: RQ-ask-reply-takes-a-record
title: Reply Reads a Record Again
---
`chips reply <record>` reads a record, compares it with its two fingerprints, and prints the text of
the reply again. It sends nothing. It ends with 0 only when each of these steps is good, and it
stops with 3 at the first one that is not:

1. `record.txt` has [the one form](RQ-ask-record-has-one-form.md), and its address is
   [clear](RQ-ask-sends-to-a-clear-address.md). When not, there is one line, which starts with
   `<record>/record.txt:<number>: `. The number is that of the first wrong line, or the one that a
   missing line must have. When chips cannot read the file, the line starts with
   `<record>/record.txt: `.
2. `request.json` and `reply.json` have the fingerprints of the record. For each one that does not,
   or that chips cannot read, there is one line. It starts with `<record>/request.json: ` or
   `<record>/reply.json: `, in this order.
3. [The reply has a complete text](RQ-ask-takes-only-a-complete-text.md). When not, there is one
   line, which starts with `<record>/reply.json: `.

Each file must be a regular file of at most 16 MiB. With another number of words, chips ends with 2,
and standard error shows `chips reply <record>`. `chips reply --help` shows the usage on standard
output and ends with 0.
