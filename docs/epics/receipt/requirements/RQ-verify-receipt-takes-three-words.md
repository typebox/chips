---
id: RQ-verify-receipt-takes-three-words
title: Verify Receipt Takes Three Words
---
`chips verify-receipt` takes a receipt, a signature and a list of signers, in this order. Each one
is the name of a file. With another number of words it is a wrong command line. Then it ends with 2,
and standard error shows `chips verify-receipt <receipt> <signature> <signers>`.
