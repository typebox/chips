---
id: DD-debt-does-not-change-the-older-gates
title: A Debt Does Not Change the Older Gates
---
`chips gate` and `chips gate-with-waivers` do not know debts. They do not look at `chips.debts`.

**Why:** `chips gate` takes no date, so it cannot know which debt is late. The older gates also stay
small, and each of them answers one question. New questions come to the full gate as gate questions,
and not as a fourth gate.
