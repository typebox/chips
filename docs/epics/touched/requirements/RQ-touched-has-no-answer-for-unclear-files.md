---
id: RQ-touched-has-no-answer-for-unclear-files
title: The Change Has No Answer for Unclear Files
---
chips looks at these things in this order. When one of them is unclear, it gives its lines, says
nothing about the next ones, and ends with 3.

1. **The requirements.** When `chips find <folder>` has no list, its messages are the lines.
2. **The tests.** When a file with tests is unclear, the lines are those of
   [`chips approval`](../../approval/requirements/RQ-approval-has-no-answer-for-unclear-files.md).
3. **[The folder of the traces](RQ-touched-reads-a-folder-of-traces.md).**
4. **[The form of the diff](RQ-touched-refuses-an-unclear-diff.md).**
5. **[The files of the diff](RQ-touched-needs-the-folder-before-the-change.md).**
6. **The files of the traces.** For each file that chips cannot read, there is one line, which
   starts with `<path>: `. Two traces can name the same file, and then there is one line for it. The
   lines are in the order of the bytes of their paths. Traces for an id that is not in the list do
   not count.
