---
id: RQ-graph-names-what-nobody-knows
title: The Graph Names What Nobody Knows
---
`unknown` has each requirement of the list with no current trace, also when it has nothing to do
with the file. `why` is one of these two words:

- `missing`: there is no trace for it in `<traces>`.
- `old`: there is one, but [it is not
  current](../../trace/requirements/RQ-trace-is-old-when-a-file-changed.md).

A requirement with no test can have no trace, so it is always here. Without this list, an empty list
of requirements looks as if nothing can break. chips uses no line of an old trace.

Two empty lists say only that no current trace has the line. A coverage tool does not count each
line that a program needs.
