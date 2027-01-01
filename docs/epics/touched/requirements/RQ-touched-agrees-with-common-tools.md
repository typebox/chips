---
id: RQ-touched-agrees-with-common-tools
title: Git Writes the Diff
---
A diff that `git diff --no-renames` writes works when a line changes, and when each file in it is a
text file before and after the change. chips refuses a link, a submodule, and a file that becomes a
folder or the other way. Paths with a letter that is not ASCII need `git -c core.quotePath=false`.
The same files give the same bytes on Windows, on Linux and on macOS.

chips writes no file, starts no other program, uses no network and does not ask the clock.

**Check:** Cases for the form, on each computer of the pipeline. By hand for the rest: the judge
compares chips with a second program on random changes that Git writes, and reads the code.
