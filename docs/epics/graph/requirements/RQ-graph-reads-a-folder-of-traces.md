---
id: RQ-graph-reads-a-folder-of-traces
title: The Graph Reads a Folder of Traces
---
Each file in `<traces>` is the trace of one requirement. Its name is `<id>.txt`, and it has [the
form of a trace](../../trace/requirements/RQ-trace-has-one-form.md) for the same id. chips does not
look at a name that starts with a dot.

chips refuses each other file, each folder and each link in it. For each one there is one line on
standard error, in the order of the bytes of their names. It starts with `<traces>/<name>: `. When a
line of the trace is wrong, it starts with `<traces>/<name>:<number>: `, as for `chips check-trace`.
chips checks the form of the whole trace first. Only when the form is right and the id is another
one, this is line 2. `<traces>` is as it is on the command line, and it can be a link itself. Names
that are not UTF-8 or that have a control character get one line together, also when there are many.
It starts with `<traces>: `, and it comes first.

When chips cannot list `<traces>`, there is one line, which starts with `<traces>: `. When chips
refuses something here, it ends with 3.

A trace for an id that is not in the list must have the right form too. After that, it means
nothing.
