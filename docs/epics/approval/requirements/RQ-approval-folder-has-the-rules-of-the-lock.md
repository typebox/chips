---
id: RQ-approval-folder-has-the-rules-of-the-lock
title: The Folder of the Approvals Has the Rules of the Lock
---
The approvals are in the folder `chips.approvals` in `<folder>`. The approval of a requirement is
`chips.approvals/<id>.txt`, and its signature is `chips.approvals/<id>.txt.sig`. So a requirement
has at most one approval.

The rules for this folder, its name and the names in it are those of the lock for `chips save`. Read
`chips.approvals` for `chips.lock`, and an approval for a receipt. So chips refuses:

- an approval for a requirement that is not in the list
- an approval for another id than that of its name
- a signature with no approval next to it

As on day 18, chips also reads each signature that has an approval next to it. It refuses a
signature that does not have [the form of day
3](../../signature/requirements/RQ-verify-takes-one-clear-signature.md). It does this also when it
refuses the approval.
