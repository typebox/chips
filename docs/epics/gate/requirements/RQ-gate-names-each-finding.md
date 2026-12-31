---
id: RQ-gate-names-each-finding
title: The Gate Names Each Finding
---
When there is an answer and it is no, chips ends with 1 and standard output is empty. For each
finding, standard error has one line: the id, `:`, a space, one of these words, `:`, a space and a
reason.

- `receipt`: there is no receipt for the requirement in the lock.
- `requirement`: the receipt is not for the requirement as it is now.
- `build`: the receipt is not for `<build>`.
- `signature`: there is no signature next to the receipt, or `chips check` says no to the signature.

A requirement with no receipt has only the finding `receipt`. For each other requirement, chips
names each point that does not agree. There is no line for a requirement with a current receipt.

The lines are in the order of the bytes of the ids. For one id, `requirement` comes first, then
`build`, and then `signature`.
