---
id: RQ-gate-needs-each-current-receipt
title: The Gate Needs Each Current Receipt
---
`chips gate <folder> <build> <signers>` says yes only when each requirement in the list of `chips
find <folder>` has a current receipt in the lock of `<folder>`. The signature of the receipt is the
file `chips.lock/<id>.txt.sig`.

A receipt is current when `chips check` says yes for the requirement, `<build>`, the receipt, its
signature and `<signers>`.
