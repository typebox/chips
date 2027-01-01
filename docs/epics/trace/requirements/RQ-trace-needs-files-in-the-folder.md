---
id: RQ-trace-needs-files-in-the-folder
title: Each File That Ran Is in the Folder
---
Each record with a line that ran must name a regular file in `<folder>`. chips looks at these
records only.

- chips reads each `\` in the path as `/`.
- **A path that starts with `/`, or with one letter and `:`,** is a full path. It must start with
  the full path of `<folder>` and a `/`. This can be the path as the system gives it, or the one
  after each link in it. The letter of a drive can be small or large. The part after it is the path
  in the folder. A relative `<folder>` starts at the current folder as the system call gives it. The
  variable `PWD` does not count.
- **Each other path** is a path in `<folder>` already. Some tools count from another folder, and
  chips cannot see that.
- **In the path in the folder**, no part is empty, and no part ends with a dot or a space. It does
  not start with one letter and `:`, and there is no control character in it.
- **Each part has the name that is on the disk**, also with the same capitals. No part is a link.
- **chips can read the file, and it has each line that ran.** There is one line for each `\n`, and
  one more for text after the last `\n`.

When something here is not true, [chips refuses the report](RQ-trace-refuses-an-unclear-report.md).
The line that it names is the one with `SF`. Sometimes only a line is not in the file. Then it is
the first `DA` with such a line and a count of more than 0. When there are more, it names the first
wrong record. For a `DA`, this is the record in which it is.
