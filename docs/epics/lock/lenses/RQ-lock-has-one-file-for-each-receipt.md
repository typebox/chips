---
lens-of: RQ-lock-has-one-file-for-each-receipt
---
## Lens: why

One place holds the newest receipt of each requirement. Then a person or a pipeline knows where to
look.

## Lens: engineer

The file is the receipt itself, so each tool that reads a receipt also reads the lock. The older
receipt stays in the history of Git.

## Lens: business analyst

Open the folder and you see which promises have a receipt. The name of the file is the name of the
promise.
