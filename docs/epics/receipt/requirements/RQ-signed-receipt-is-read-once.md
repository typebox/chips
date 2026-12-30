---
id: RQ-signed-receipt-is-read-once
title: chips Looks at a Receipt One Time
---
`chips verify-receipt` opens the receipt one time and reads it one time. It checks the form, checks
the signature, and prints, all from the same bytes in memory.

**Check:** By hand. The judge counts on Linux how often chips opens the file, and reads the code.
