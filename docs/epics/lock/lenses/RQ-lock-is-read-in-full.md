---
lens-of: RQ-lock-is-read-in-full
---
## Lens: why

A damaged receipt that chips leaves out in silence looks like a receipt that nobody made. So chips
says it at once, and not on the day when you need it.

## Lens: engineer

The usual damage is a merge that nobody finished: Git puts lines such as `<<<<<<<` in the file.
chips does not repair it, also when the new receipt is for the same id. Delete the damaged file, and
save again.

## Lens: business analyst

When chips names a file in the lock, a person must look at it. The other receipts are safe.
