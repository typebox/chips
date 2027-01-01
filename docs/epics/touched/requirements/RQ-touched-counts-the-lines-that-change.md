---
id: RQ-touched-counts-the-lines-that-change
title: The Change Counts the Old Lines
---
The trace has the numbers of the lines before the change. So chips counts only old lines:

- A removed line touches its own number.
- A changed line is a removed line and a new one.
- New lines with no removed line next to them touch the old line before them and the old line after
  them. At the start or the end of the file, there is only one.
- A moved line is a removed line in one place and a new line in the other. Both places count.

In a hunk, the lines with `-` and `+` that follow each other are one block. Each block with no `-`
is new lines. The other lines of the hunk are there only to find the place, and they touch nothing.

A new file touches no line. In the diff of a removed file, each line has a `-`, so the change
touches each of them.
