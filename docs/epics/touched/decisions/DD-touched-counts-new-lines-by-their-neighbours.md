---
id: DD-touched-counts-new-lines-by-their-neighbours
title: New Lines Count by Their Neighbours
---
New lines touch the old line before them and the old line after them.

**Why:** No trace can have a line that is new. There were three ways:

- New lines touch nothing. Then a `return` in the middle of a function touches nothing, and that is
  wrong.
- New lines touch the full file. Then each small change touches each requirement of the file, and
  nobody reads the answer.
- New lines touch their neighbours. This is right in the middle of a function that the tests ran.

The third way still makes mistakes. A new function directly after another one can touch that one.
And a new line in an `if` that no test ran touches nothing, when both neighbours did not run.
