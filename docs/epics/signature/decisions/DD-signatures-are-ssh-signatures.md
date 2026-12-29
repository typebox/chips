---
id: DD-signatures-are-ssh-signatures
title: Signatures Are SSH Signatures
---
chips checks signatures in the format of OpenSSH, which `ssh-keygen -Y sign` makes.

**Why:** The keys, the tool to sign and an outside judge are there already. No server is needed.
