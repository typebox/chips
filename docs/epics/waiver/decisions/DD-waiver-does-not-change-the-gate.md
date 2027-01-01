---
id: DD-waiver-does-not-change-the-gate
title: A Waiver Does Not Change the Gate
---
`chips gate` does not know waivers. `chips gate-with-waivers` is a command of its own, in a plugin
of its own.

**Why:** A team can want a gate that nobody can go around. They take `chips gate`, and no waiver
changes its answer. The script that releases says which of the two gates it takes, and everybody can
read that.
