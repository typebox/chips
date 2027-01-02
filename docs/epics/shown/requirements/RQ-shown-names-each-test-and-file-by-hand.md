---
id: RQ-shown-names-each-test-and-file-by-hand
title: Shown Names Each Test and Each File by Hand
---
The files are [clear](RQ-shown-needs-clear-files.md). When each requirement has a test with its tag
or a file by hand, or both, chips ends with 0. Standard output has these lines for each requirement,
in this order:

1. One line for each test with its tag. First come the lines of `chips tests`, then those of
   `chips rust-tests`, `chips dotnet-tests` and `chips python-tests`. In each of the four groups,
   the lines are in the order of that command. Each line is byte for byte the line of the command
   that finds this test:

   ```text
   <id>  <path>:<line>
   ```

2. One line for its file by hand, when there is one. After `by hand: ` comes the text of its line
   `how`, with no change:

   ```text
   <id>  by hand: <how>
   ```

There are two spaces after the id, and each line ends with one `\n`. The requirements are in the
order of the bytes of the ids. There is no other line.
