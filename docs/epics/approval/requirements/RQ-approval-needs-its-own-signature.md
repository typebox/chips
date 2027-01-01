---
id: RQ-approval-needs-its-own-signature
title: An Approval Needs Its Own Signature
---
The signature of an approval has the purpose `chips-approval`. A person in `<signers>` must have
signed the exact bytes of the approval. When there is no signature, or `chips verify` says no to it,
the full gate has the finding `approval-signature`. A signature with a wrong form is no finding:
[there is no answer](RQ-approval-has-no-answer-for-unclear-files.md).

A signature with the purpose of a receipt or of a waiver is not good here.
