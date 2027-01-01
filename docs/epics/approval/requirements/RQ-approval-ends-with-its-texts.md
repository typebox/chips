---
id: RQ-approval-ends-with-its-texts
title: An Approval Ends When the Requirement or a Test Changes
---
The full gate compares the two fingerprints of an approval with the files of today.

- When `requirement-sha256` is not the fingerprint of the requirement, it has the finding
  `approval-requirement`.
- When `tests-sha256` is not [the fingerprint of its
  tests](RQ-approval-counts-each-file-with-a-test.md), it has the finding `approval-tests`.

So a file with a test that changes, that is new, that is gone or that has another path ends the
approval. A new build, a new date or a changed lens does not.
