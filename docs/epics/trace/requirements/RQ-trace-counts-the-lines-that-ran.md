---
id: RQ-trace-counts-the-lines-that-ran
title: A Trace Counts the Lines That Ran
---
In the report, `DA:<line>,<count>` says how often a line ran. A line ran when its count is more than
0. A file is in the trace when one or more of its lines ran.

One file can have more than one record, and one line can have more than one `DA`. Then a line ran
when one of them says so.

chips reads no other kind of line, such as `FN`, `BRDA` or `LH`. So a wrong sum in the report
changes nothing.
