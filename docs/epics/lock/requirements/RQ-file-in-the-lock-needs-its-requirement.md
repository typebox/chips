---
id: RQ-file-in-the-lock-needs-its-requirement
title: A File in the Lock Needs Its Requirement
---
chips refuses each file in the lock with an id that is not in the list of `chips find <folder>`. It
also refuses `<id>.txt.sig` when `<id>.txt` is not there.
