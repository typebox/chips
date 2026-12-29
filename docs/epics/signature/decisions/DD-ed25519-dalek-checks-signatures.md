---
id: DD-ed25519-dalek-checks-signatures
title: The Crate ed25519-dalek Checks Signatures
---
The core uses the crate `ed25519-dalek` for the mathematics of a signature, with its default
features off. It calls the strict check, `verify_strict`. The code that reads the SSH format is our
own.

**Why:** We do not write our own cryptography, because an error there is hard to see. The first
choice was `ed25519-compact`, which is much smaller. A review on 2026-12-30 found a signature that
it accepts and that `ssh-keygen` refuses. That breaks a requirement, so the small size does not
count.
