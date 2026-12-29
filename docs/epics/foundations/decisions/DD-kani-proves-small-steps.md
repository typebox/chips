---
id: DD-kani-proves-small-steps
title: Kani Proves Small Steps
---
Where a wrong "yes" is dangerous and examples can miss the bad input, Kani proves one small
function, up to a set size. A text says why that step is enough. A proof must fail when we plant a
mistake.

**Why:** Kani gave no answer in a useful time for a full list, for a `Vec` that grows and for a
chain of iterators.
