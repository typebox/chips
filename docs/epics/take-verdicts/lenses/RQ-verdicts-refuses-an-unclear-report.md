---
lens-of: RQ-verdicts-refuses-an-unclear-report
---
## Lens: why

A line that chips cannot read can be the one that says `FAILED`. So chips does not go over it.

## Lens: engineer

A field that chips does not read can have any value that `serde_json` can read, and a message that
chips does not know means nothing. New versions of the tools add such fields. A name that is two
times in one object has no rule here.

## Lens: business analyst

When this happens, look at the tool that wrote the report. A usual reason is two reports in one
file.
