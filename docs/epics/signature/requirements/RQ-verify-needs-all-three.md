---
id: RQ-verify-needs-all-three
title: A Yes Needs the Bytes, the Purpose and the Person
---
`chips verify` says yes only when a person in the list of signers signed exactly these bytes for
exactly this purpose. When one of the three is different, the answer is no, and it ends with 1. Then
standard output is empty, and standard error says a reason.
