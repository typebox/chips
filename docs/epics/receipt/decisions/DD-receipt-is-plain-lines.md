---
id: DD-receipt-is-plain-lines
title: A Receipt Is Plain Lines
---
A receipt is plain lines of the form `name: value`, as evidence is. It is not JSON.

**Why:** A person signs the file that they read. JSON has many ways to write one content, and each
one has other bytes, so the signature needs extra rules. Plain lines have one way, and the core
needs no reader for JSON.
