---
id: DD-touched-never-runs-a-test
title: The Change Never Runs a Test
---
`chips touched` only says what a change touches. It does not run a test, and it does not say that
the change is good.

**Why:** chips runs no other program since day 5, where [a person gives it the verdict of the
tool](../../evidence/decisions/DD-evidence-is-plain-lines.md). The answer is a list of ids. So a
script can choose the tests from it, in each language.

An answer with no `code` does not replace the full run. The traces know only what the tests ran one
time. So run all tests before a release, and use this answer to start with the right ones.
