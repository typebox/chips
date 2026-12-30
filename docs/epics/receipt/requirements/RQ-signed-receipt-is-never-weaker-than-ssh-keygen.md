---
id: RQ-signed-receipt-is-never-weaker-than-ssh-keygen
title: A Signed Receipt Passes ssh-keygen Too
---
When `chips verify-receipt` says yes, `ssh-keygen -Y verify` also accepts the stored receipt, with
the same signature and list, the same name and the purpose `chips-receipt`.

**Check:** Cases, with answers from `ssh-keygen`. The judge also changes receipts and signatures in
many random ways and compares the two tools.
