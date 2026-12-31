---
id: RQ-lock-is-read-in-full
title: The Lock Is Read in Full
---
`chips save` reads each receipt in the lock before it writes. A name in the lock is `<id>.txt` or
`<id>.txt.sig`, and `<id>` has the form of the id of a requirement. chips refuses each file with
another name, and each folder. It refuses `<id>.txt` when it is not a receipt as for `chips
verify-receipt`, or when the receipt is for another id. It does not open `<id>.txt.sig`, and it does
not look at a name that starts with a dot.
