---
id: RQ-waived-gate-names-each-finding
title: The Gate With Waivers Names Each Finding
---
When there is an answer and it is no, chips ends with 1 and standard output is empty. Standard error
names each requirement with no current receipt and no current waiver.

For each of these requirements, the lines of `chips gate` come first. Then, when there is a waiver
for it, comes one line for each point of the waiver that does not agree. Such a line is the id, `:`,
a space, one of these words, `:`, a space and a reason:

- `waiver-requirement`: the waiver is not for the requirement as it is now.
- `waiver-signature`: there is no signature next to the waiver, or `chips verify` says no to it.
- `waiver-last-date`: the last date is before `<today>`.

The points are in this order, and the requirements are in the order of the bytes of their ids. There
is no line for another requirement, and no other line.
