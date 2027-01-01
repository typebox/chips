---
id: RQ-approval-agrees-with-common-tools
title: Common Tools Give the Same Approval
---
`sha256sum` gives both fingerprints of an approval, and `ssh-keygen` accepts and refuses the same
signatures. A person can write the text with no chips, and the full gate takes it.

`chips approval` and the full gate do not ask the clock. They use no network and start no other
program. They open each file one time and read it one time. The limit for the memory on day 19 is
for a build. The tests come on top: chips can keep the text of each test file.

**Check:** The cases for the fingerprints and the signatures. By hand for the rest: the judge counts
on Linux how often chips opens each file, and reads the code.
