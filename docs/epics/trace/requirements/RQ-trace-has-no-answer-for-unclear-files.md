---
id: RQ-trace-has-no-answer-for-unclear-files
title: There Is No Answer About a Trace for Unclear Files
---
Both commands look at these things in this order. When one of them is unclear, chips gives its
lines, says nothing about the next ones, and ends with 3.

1. **The requirements.** When `chips find <folder>` has no list, its messages are the lines.
2. **The id**, only for `chips trace`. When it is not in the list, there is one line, which starts
   with `<id>: `.
3. **The tests.** When a file with tests is unclear, the lines are those of
   [`chips approval`](../../approval/requirements/RQ-approval-has-no-answer-for-unclear-files.md).
4. **The report or the trace.**
5. **The files of the trace**, only for `chips check-trace`. For each file that chips cannot read,
   there is one line, which starts with `<path>: `.
