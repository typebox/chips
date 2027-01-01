---
id: RQ-touched-needs-the-folder-before-the-change
title: The Change Needs the Folder Before the Change
---
`<folder>` is the repository before the change. chips compares each old line of the diff with the
file there, and ends with 3 at the first one that is not the same. There is one line on standard
error, which starts with `<diff>:<number>: `:

- A file of the diff is not there, chips cannot read it, or it is no regular file. A link is none.
  The number is that of the line with its path.
- A new file has the name of something that is there, or a part of its path is not a folder. It is
  the same when the diff removes what is there. This is the number of the line with `+++`. A name
  with other capitals is another name, on each system.
- An old line has another text, or it is after the end of the file. This is the number of that line
  in the diff. One `\r` at the end does not count.
- A hunk with only new lines starts after the end of the file. This is the number of the line with
  `@@`.
- A removed file has a line that is not in the diff. This is the number of the line with its path.
  chips looks at this after the old lines of that file.

chips checks the files in the order of the diff.
