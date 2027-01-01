---
id: RQ-waiver-ends
title: A Waiver Ends
---
A waiver is current when these three points all agree:

- **The requirement:** the fingerprint in the waiver is that of the requirement as it is now.
- **The signature:** a person in `<signers>` signed exactly the bytes of the waiver, for the purpose
  `chips-waiver`. The signature is the file `<id>.txt.sig` next to it, and the rules are those of
  `chips verify`.
- **The last date:** `<today>` is the last date of the waiver, or a date before it.

A waiver names no build, so it is for each build.
