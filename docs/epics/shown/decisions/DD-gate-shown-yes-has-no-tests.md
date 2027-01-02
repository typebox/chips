---
id: DD-gate-shown-yes-has-no-tests
title: A Yes Does Not List the Tests
---
In a yes of the full gate, a file by hand has a line, and a test has none.

**Why:** A yes must be short enough to read before a release. A repository can have thousands of
tests, and a program runs them again each time. The work by hand is different: when a person forgets
it, no program sees that. So the yes shows exactly this work to the person who decides.

`chips shown` prints each test with its line, for a person who wants the full list.
