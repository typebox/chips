---
lens-of: RQ-signed-receipt-is-read-once
---
## Lens: why

Between two looks, somebody can put another file there. Then chips checks one text and shows you
another one.

## Lens: engineer

This error has a name, "time of check to time of use". `check_signature` takes a reader, and bytes
in memory are a reader too. A receipt is small, so it fits in memory.

## Lens: business analyst

What `chips verify-receipt` prints is what the signature is for, also when somebody changes the file
at that moment.
