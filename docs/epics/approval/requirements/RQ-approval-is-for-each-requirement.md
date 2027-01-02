---
id: RQ-approval-is-for-each-requirement
title: Each Requirement Needs an Approval When the Folder Is There
---
When `<folder>` has a folder `chips.approvals`, `chips full-gate` says yes only when each
requirement has an approval with no finding. This is also true when the folder holds no approval. A
requirement with no approval has the finding `approval`.

When there is no such folder, the full gate asks for no approval. Then it reads the tests only when
another gate question needs them.

A waiver or a debt does not replace an approval, and an approval does not replace a receipt. The
older gates do not look at approvals.

Each finding is one line on standard error: the id, `: `, its name, `: ` and a reason. For one
requirement, the line of its debt comes first. After it come `approval`, or those that are true of
`approval-requirement`, `approval-tests` and `approval-signature`, in this order.
