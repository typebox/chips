---
id: RQ-check-needs-all-three-to-agree
title: A Current Receipt Needs All Three to Agree
---
`chips check` says yes only when all of these are true:

- `requirement`: the id and the fingerprint in the receipt are those of the requirement.
- `build`: the fingerprint in the receipt is that of the build.
- `signature`: a person in the list of signers signed exactly this receipt, for the purpose
  `chips-receipt`.

When there is an answer, and one or more of them are false, chips ends with 1 and standard output is
empty. For each one that is false, standard error has its word from above, a colon, a space and a
reason. It has this for no other one.
