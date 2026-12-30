---
id: RQ-receipt-has-one-form
title: A Receipt Has One Form
---
When all three agree, `chips receipt <requirement> <build> <evidence>` prints one receipt and ends
with 0. The receipt is the line `receipt: 1` and one `\n`, and then each byte of the evidence with
no change. A YAML reader finds the same seven names and the same values as text.

**Check:** Cases for the bytes. The judge reads each receipt of the cases, and of random files, with
PyYAML.
