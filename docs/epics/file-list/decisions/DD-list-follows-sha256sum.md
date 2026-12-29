---
id: DD-list-follows-sha256sum
title: The List Follows sha256sum
---
The list of day 2 has the form that `sha256sum --text` writes. chips refuses each name that
`sha256sum` writes in another way.

**Why:** A person can then check a fingerprint with a tool that knows nothing about chips. A special
form for such names would be one more requirement for each build.
