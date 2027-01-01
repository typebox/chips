---
id: RQ-touched-names-what-nobody-knows
title: The Change Names What Nobody Knows
---
With no current trace, chips cannot say which lines the tests ran. Then the line of the requirement
has one of these two words, also when the diff has nothing to do with it:

- `missing`: there is no trace for it in `<traces>`.
- `old`: there is one, but [it is not
  current](../../trace/requirements/RQ-trace-is-old-when-a-file-changed.md).

chips uses no line of an old trace. `untouched` and `file` say only that the tests did not run the
lines of the change. A coverage tool does not count each line that a program needs.
