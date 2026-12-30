---
id: RQ-check-agrees-with-common-tools
title: Common Tools Agree With Each Yes
---
When `chips check` says yes, `sha256sum` gives the two fingerprints that the receipt has.
`ssh-keygen -Y verify` then also accepts the signature for the same person and the purpose
`chips-receipt`.

**Check:** Cases, with answers from these two tools. The judge also compares them on many random
sets of files.
