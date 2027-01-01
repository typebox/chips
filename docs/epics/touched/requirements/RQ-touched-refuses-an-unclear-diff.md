---
id: RQ-touched-refuses-an-unclear-diff
title: The Change Refuses an Unclear Diff
---
chips reads the form of `git diff`. The output of `diff -u` for one file has it too. That of
`diff -r` for two folders does not name each new file and each removed file in this way. chips reads
the full diff before it looks at a file. At the first wrong line, it ends with 3. There is one line
on standard error, which starts with `<diff>:<number>: `. When the diff ends too early, this is the
number after its last line.

- **Ends of lines.** One `\r` at the end of a line is not a part of it. Bytes of UTF-8 that mark the
  start of the file do not count.
- **The paths.** Outside of a hunk, each line that starts with `--- ` is the start of a file. It is
  `--- a/<path>`, and the next line is `+++ b/<path>`. After the path, a tab and more text can
  follow. A path has the form of [a path in a
  trace](../../trace/requirements/RQ-trace-has-one-form.md). Both paths are the same. For a new
  file, the first one is `/dev/null`, and for a removed file, the second one. Each file is in the
  diff one time.
- **The hunks.** One or more hunks follow. Each one starts with
  `@@ -<first>,<count> +<first>,<count> @@`, and a space and more text can follow. Without
  `,<count>`, the count is 1. A number has no 0 before it and at most 18 digits. Its lines follow:
  as many old and as many new ones as it says.
- **The numbers of a hunk.** Not both counts are 0. When the count of the old lines is not 0, the
  first old line is not 0. With the count 0, it is the line before the new lines. Hunks are in the
  order of their old lines, and no two have the same one. So `-5,0` can follow `-5`, but not the
  other way. Two hunks with `-5,0` are fine. The old side of a new file is `-0,0`, and the new side
  of a removed file has the count 0. The first number of the new side has no meaning.
- **The lines of a hunk.** They start with a space, a `-` or a `+`. An empty line is the same as one
  space. A line that starts with `\` has no meaning, and it cannot be the first one. After the last
  line of a hunk, it is still a part of the hunk.
- **Other lines** before a file are text, and chips does not look at them. So a patch with a message
  is fine.

chips refuses what it cannot read, because a change that it leaves out looks as if it touches
nothing. Outside of a hunk, these starts are wrong: `rename from `, `copy from `, `Binary files `,
`GIT binary patch`, `diff --cc `, `diff --combined `, `* Unmerged path `, `Submodule `, `+++ ` and
`@@`. On the line after a hunk, a space, a `+` or a `-` at the start is wrong too. Only two lines
are fine there: the `--- ` of the next file, and the line `-- ` at the end of a patch.

A change with no changed line, such as a new mode or an empty file, has no line `--- `. So it is not
in the answer.

When no line changes in the diff, there is one line, which starts with `<diff>: `. It is the same
when chips cannot read `<diff>`, and when it has more than 64 MiB. Each time chips ends with 3.
