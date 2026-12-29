---
id: RQ-verify-is-never-weaker-than-ssh-keygen
title: chips Never Says Yes When ssh-keygen Says No
---
When `ssh-keygen -Y verify` refuses a signature for the same file, list, name and purpose, `chips
verify` never says yes.

**Check:** Cases, with answers from `ssh-keygen`. The judge also changes good signatures in many
random ways and compares the two tools.
