---
id: RQ-ask-agrees-with-common-tools
title: Common Tools Can Check a Record
---
`sha256sum` gives the same fingerprints for `request.json` and `reply.json` as `record.txt` has.
When chips prints a text, each program that reads JSON can read `reply.json`. It can also read each
`request.json` that chips sent. To send `request.json` again, a person needs only a common tool such
as `curl`.

chips starts no other program and does not ask the clock for a record.

**Check:** Cases for the fingerprints and for what the false server gets. By hand for the rest: the
judge compares chips with a second program on random calls and records, and reads the code.
