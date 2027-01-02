---
id: RQ-shown-names-each-requirement-with-neither
title: Shown Names Each Requirement With Neither
---
The files are [clear](RQ-shown-needs-clear-files.md). When one or more requirements have no test
with their tag and no file by hand, chips ends with 1 and standard output is empty. Standard error
has exactly this line for each of them, and no other line:

```text
<id>: shown: no test has its tag, and no file in chips.byhand says how to show it
```

The full line is fixed, and nothing comes after the last word. The lines are in the order of the
bytes of the ids. A requirement with a test or a file has no line.
