---
lens-of: RQ-save-takes-only-a-receipt-of-today
---
## Lens: why

A receipt for old words says nothing about the words of today. The lock must not start with one.

## Lens: engineer

This is the point `requirement` of `chips check`. chips does not look at the build here, because
`chips save` does not know it. A receipt that is already in the lock can be for old words, and that
is no error for `chips save`.

## Lens: business analyst

When somebody changed the promise after the test, test it again and save the new receipt.
