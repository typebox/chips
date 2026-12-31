---
id: RQ-gate-memory-stays-small
title: The Gate Takes a Build of Any Size
---
`chips gate` checks a build of 1 GiB with less than 64 MiB of memory. The requirements, the receipts
and the signatures can use memory for their own size.

**Check:** By hand. No case shows this, because the file is too large for this repository. The judge
also changes the last byte of such a build, and then the answer must be a no.
