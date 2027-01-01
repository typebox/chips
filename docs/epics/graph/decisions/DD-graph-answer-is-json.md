---
id: DD-graph-answer-is-json
title: The Answer of the Graph Is JSON
---
The answer of `chips graph` is JSON, and not plain lines.

**Why:** [Evidence](../../evidence/decisions/DD-evidence-is-plain-lines.md) and
[receipts](../../receipt/decisions/DD-receipt-is-plain-lines.md) are plain lines, because a person
reads and signs them. Nobody signs this answer. A program reads it, such as an editor, a script or
an AI model, and it has lists in lists. Most languages can read JSON with no new dependency.

chips still writes the answer in only one way. So two people can compare their answers byte for
byte.

The answer has each trace in full. For a line that many tests run, it can be very long. A program
takes the parts that it needs, and it must always take `unknown` too.
