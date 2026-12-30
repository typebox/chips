---
lens-of: RQ-signed-receipt-is-exact
---
## Lens: why

A person can sign anything, also a letter. A good signature on a letter must never look like a
receipt.

## Lens: engineer

The 11 bytes are the first line, because the evidence can have 1 MiB. The function that reads the
evidence counts from the first line of the evidence, so its line numbers are one too small here. A
receipt with `fail` does not exist, so `fail` is a wrong line and not a "no".

## Lens: business analyst

chips does not say yes to a strange document only because somebody signed it.
