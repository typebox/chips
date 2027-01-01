---
id: RQ-waived-gate-needs-a-receipt-or-a-waiver
title: The Gate With Waivers Needs a Receipt or a Waiver
---
`chips gate-with-waivers <folder> <build> <signers> <today>` looks at each requirement in the list
of `chips find <folder>`. It says yes only when each one has a current receipt in the lock, or a
current waiver.

A receipt is current as for `chips gate <folder> <build> <signers>`. When a requirement has both,
the receipt counts, and chips does not name the waiver.
