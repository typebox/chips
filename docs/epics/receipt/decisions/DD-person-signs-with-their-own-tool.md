---
id: DD-person-signs-with-their-own-tool
title: A Person Signs With Their Own Tool
---
chips has no command to sign. A person reads the receipt and signs it with `ssh-keygen -Y sign -n
chips-receipt`.

**Why:** A tool that signs needs the private key, or must ask for it. chips never does that. A
person who signs with their own tool also sees that a signature is their act, and not a step of
chips.
