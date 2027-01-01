---
id: RQ-debts-have-their-own-folder
title: Debts Have Their Own Folder
---
The debts are in the folder `chips.debts` in `<folder>`. The debt for a requirement is
`chips.debts/<id>.txt`. So a requirement has at most one debt.

The rules for this folder, its name and the names in it are those of the lock for `chips save`, but
with no signatures. Read `chips.debts` for `chips.lock`, and a debt for a receipt. So chips refuses
each `.txt.sig` there. It also refuses a debt for a requirement that is not in the list, and a debt
for another id than that of its name. When there is no such folder, there is no debt, and that is no
error.
