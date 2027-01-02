---
id: RQ-gate-shown-agrees-with-shown
title: The Full Gate Agrees With Shown
---
Take a folder with `chips.byhand` for which the full gate has an answer. Then `chips shown` has an
answer for it too.

- When `chips shown` says no, the full gate says no. Its findings of this question are exactly the
  lines of `chips shown`, in the same order.
- When the full gate says yes, `chips shown` says yes too. The lines for the files by hand are the
  same in both, in the same order.

The full gate can say no when `chips shown` says yes, because it asks more than one question.

**Check:** Cases. The judge also asks both commands about many random repositories, and compares the
answers with a second program.
