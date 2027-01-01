---
id: RQ-waived-gate-shows-each-waiver
title: A Yes Shows Each Waiver
---
When the answer is yes, chips prints one line for each requirement and ends with 0. The lines are in
the order of the bytes of the ids.

- With a current receipt, the line is that of `chips gate`: the id, two spaces and the name of the
  signer.
- With a current waiver, the line is the id, two spaces, the name of the signer of the waiver, and
  two spaces. Then come `waiver until `, the last date, `: ` and the reason.
