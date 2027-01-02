---
id: DD-gate-questions-share-the-tests
title: Gate Questions Share the Tests
---
Two gate questions need the tests now: the approvals, and how each requirement is shown. chips reads
the tests for the first one that needs them. The second one gets the same result. When chips refuses
a test, its line is there one time.

**Why:** [The full gate opens each file one
time](../requirements/RQ-gate-shown-opens-each-file-one-time.md), and that promise is older than
this question. Two reads can also give two answers about one file. And when one wrong test has two
lines, a person looks for two mistakes.

Before this day, chips read the tests only for the approvals. Now one of the two folders is enough.
So the lines for the tests belong to no single question. They have one place: after the folder of
the approvals, and before the files by hand. That is also where they are when only one of the two
folders is there.
