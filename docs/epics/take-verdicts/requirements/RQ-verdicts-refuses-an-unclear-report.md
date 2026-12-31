---
id: RQ-verdicts-refuses-an-unclear-report
title: Verdicts Refuses an Unclear Report
---
chips refuses a report for each of these reasons, and names the first wrong line:

- A line is not one object of JSON. A line with only spaces, tabs or a `\r` is fine, and so is one
  U+FEFF at the start of the report.
- The value of a message that chips reads is not an object.
- A field that chips reads is not there or has another type.
- Two scenarios, two rows, two `pickle` messages, two `testCase` messages or two attempts have the
  same id.
- One attempt has two ends, or one file of Gherkin has two texts or two lists of scenarios.

`serde_json` reads each line. It refuses some lines that are JSON, such as very deep ones, and then
chips refuses them too.

chips also refuses a report that it cannot read, that is not UTF-8, or that is larger than 64 MiB.
Then there is no line to name.

When chips refuses the report, there is no list and chips ends with 3. Standard error has one line.
It starts with `<report>`, as it is on the command line, then `:<line>:`, a space and a reason. With
no line to name, it is `:`, a space and a reason.
