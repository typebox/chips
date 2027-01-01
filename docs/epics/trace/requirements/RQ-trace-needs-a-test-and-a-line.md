---
id: RQ-trace-needs-a-test-and-a-line
title: No Trace Without a Test and a Line
---
When nothing is unclear, chips asks two more questions. For each one with the answer no, there is
one line on standard error, in this order:

- It starts with `test: ` when no test has the tag of the requirement.
- It starts with `line: ` when no line in the report ran.

Then chips prints no trace and ends with 1.
