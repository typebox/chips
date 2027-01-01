---
id: RQ-full-gate-asks-everything
title: The Full Gate Asks Everything
---
`chips full-gate <folder> <build> <signers> <today>` says yes only when both of these are true:

- `chips gate-with-waivers` with the same four words says yes.
- No debt in `<folder>` is past its due date.

A waiver does not change the answer about a debt. A debt does not change the answer about a receipt
or a waiver.
