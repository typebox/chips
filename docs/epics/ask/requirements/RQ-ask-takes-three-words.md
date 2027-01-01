---
id: RQ-ask-takes-three-words
title: Ask Takes an Address, a Request and a Record
---
`chips ask <address> <request> <record>` sends the bytes of the file `<request>` to `<address>`,
exactly one time and with no change in them. When [the reply has a complete
text](RQ-ask-takes-only-a-complete-text.md), it prints this text and ends with 0.

chips sends only a JSON object. So `<request>` must be a regular file of at most 16 MiB, in UTF-8,
and with one JSON object in it. A U+FEFF at the start is not JSON. When it is not, there is one line
on standard error, which starts with `<request>: `. Then chips sends nothing, makes nothing and ends
with 3.

With another number of words it is a wrong command line. Then it ends with 2, and standard error
shows `chips ask <address> <request> <record>`. `chips ask --help` is the only other command line.
It shows the usage on standard output and ends with 0. When `--help` is one of the three words, it
has no special meaning.
