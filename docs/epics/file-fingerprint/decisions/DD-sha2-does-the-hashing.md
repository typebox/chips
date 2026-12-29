---
id: DD-sha2-does-the-hashing
title: SHA-256 Comes From the Crate sha2
---
The core uses the crate `sha2` for SHA-256, with its default features off.

**Why:** Our own SHA-256 code would be more to trust, not less. Code that is not in the build is
code that nobody has to trust.
