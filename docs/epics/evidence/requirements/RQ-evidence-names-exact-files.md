---
id: RQ-evidence-names-exact-files
title: Evidence Names the Exact Files
---
`<requirement>` and `<build>` are names of files. The two fingerprints in the item are those that
`chips hash` gives for these files. The id is the one that `chips read` finds in the requirement,
and it comes from the same bytes as the fingerprint of the requirement.

**Check:** Cases. The judge reads the code to see that the id and the fingerprint come from the same
bytes.
