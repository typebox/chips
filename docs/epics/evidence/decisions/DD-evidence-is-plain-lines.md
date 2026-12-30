---
id: DD-evidence-is-plain-lines
title: Evidence Is Plain Lines
---
An item of evidence is plain lines of the form `name: value`, and these lines are also YAML. It is
not JSON.

**Why:** The bytes that a person reads must be the bytes that a person signs. JSON has many ways to
write one value, so two programs can write two texts for the same evidence. Plain lines have one
way, and the core needs no reader for JSON.
