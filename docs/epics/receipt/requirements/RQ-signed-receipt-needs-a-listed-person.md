---
id: RQ-signed-receipt-needs-a-listed-person
title: A Signed Receipt Needs a Listed Person
---
`chips verify-receipt` says yes only when a person in the list of signers signed exactly the bytes
of the receipt, for the purpose `chips-receipt`. When this is not so, the answer is no, and it ends
with 1. Then standard output is empty, and standard error says a reason.

The receipt is exact, as `RQ-signed-receipt-is-exact` says. The signature and the list have the
forms and the limits that `chips verify` takes. When one of the three files has a wrong form, or
when chips cannot read it, there is no answer. This comes first: chips ends with 3 also when another
part is a clear no.
