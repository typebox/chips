---
id: DD-trace-is-not-signed
title: Nobody Signs a Trace
---
A trace has no signature, no gate reads it, and chips has no folder for it. Keep it where you want.
It is a product of a run, like a build, so you can leave it out of Git.

**Why:** A signature says that a person stands for a text. Here a tool counted lines, and a new run
gives the same answer. An old trace does not stop a release, because the promise did not change. It
only means that somebody must run the tests again.
