---
id: DD-gate-has-its-own-rule
title: The Gate Has Its Own Rule
---
The gate looks at the receipts itself. On day 13, no other plugin can add a finding or take one
away.

**Why:** Each plugin can be left out of a build. If the findings came from other plugins, a build
with fewer plugins would have fewer findings, and it would say yes too soon.
