---
id: DD-shown-believes-the-tag
title: Shown Believes the Tag
---
A tag on a test is enough for a line. chips does not run the test, does not ask for a report, and
does not say if the test fits the requirement.

**Why:** Each command has one question. This one asks if anybody thought about the requirement.
[`chips check-run`](../../check-run/README.md) compares the receipts with a report, and [the
audit](../../audit/README.md) asks an AI model if the tests fit. Both need a test first, and this
command says where there is none.
