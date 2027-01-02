---
id: RQ-gate-shown-opens-each-file-one-time
title: The Full Gate Still Opens Each File One Time
---
The full gate opens each file with tests and each file by hand one time, and reads each one time.
This is also true when the approvals need the same tests. It does not open a file by hand that it
refuses for its name alone. When `<folder>` has neither `chips.approvals` nor `chips.byhand`, it
opens no test.

The date `<today>` and the dates of files change nothing about this question. It writes no file,
uses no network, and starts no other program. The limit for the memory on day 19 is for a build. The
tests and the files by hand come on top.

**Check:** By hand. The judge counts on Linux how often chips opens each file, runs it with no
network, and reads the code. Some cases have both folders, or another date.
