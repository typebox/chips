---
id: RQ-receipt-needs-all-to-agree
title: A Receipt Needs All Three to Agree
---
chips prints a receipt only when all of these are true:

- `requirement`: the id and the fingerprint in the evidence are those of the requirement.
- `build`: the fingerprint in the evidence is that of the build.
- `verdict`: the verdict is `pass`.

When there is an answer, and one or more of them are false, chips ends with 1 and standard output is
empty. For each one that is false, standard error has its word from this list, a colon, a space and
a reason. It has this for no other one.

There is no answer when chips cannot read one of the three files, or when it refuses the requirement
or the evidence. Then chips ends with 3, also when one of the three is false.
