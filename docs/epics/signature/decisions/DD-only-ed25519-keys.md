---
id: DD-only-ed25519-keys
title: Only Ed25519 Keys
---
chips takes one type of key, `ssh-ed25519`. It refuses each other type, and does not skip it.

**Why:** One type keeps the core small. It is common, its keys are short, and it has no sizes to
choose.
