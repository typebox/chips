---
id: RQ-graph-needs-a-file-and-a-line
title: The Graph Needs a File and a Line That Are There
---
`<file>` follows [the rules for a path in a coverage
report](../../trace/requirements/RQ-trace-needs-files-in-the-folder.md). So it can have `\`, and it
can be a full path in `<folder>`. It must be a regular file with exactly this name, and chips must
be able to read it. When it is not so, there is one line on standard error, which starts with
`<file>: `.

When the file does not have the line, there is one line, which starts with `<file>:<line>: `. Both
times chips ends with 3. `<file>` is as it is on the command line.
