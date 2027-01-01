---
id: DD-gate-reads-receipts-only
title: The Gate Reads Receipts Only
---
The gate does not run a test, and it does not read the report of a test tool. The signed receipt has
all that it needs.

**Why:** A person signed the receipt, and the receipt holds each line of the evidence. A report is
from one run, and it is often gone after a week. The receipts stay in the repository, so the gate
can give the same answer years later.
