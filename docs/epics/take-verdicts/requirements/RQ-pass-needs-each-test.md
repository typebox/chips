---
id: RQ-pass-needs-each-test
title: Pass Needs Each Test
---
The verdict of a requirement is `pass` when it has one or more tests, and each of them passed. Else
it is `fail`.

A test is a scenario that has the tag of the requirement. It passed when each part of it passed. A
scenario with no `Examples:` has one part. When a scenario has `Examples:`, each row of each table
is a part, but not the row at the top of the table. With no such row in all its tables, the scenario
did not pass.
