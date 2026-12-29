---
lens-of: RQ-verify-memory-stays-small
---
## Lens: why

People sign releases, and releases are large. The machine that checks them is often small.

## Lens: engineer

An SSH signature is over a hash of the file, and not over the file. So chips needs to read the file
only one time, in small parts. The signature file can come from a stranger, so it has its own limit
of 1 MiB. The list has the same limit.

## Lens: business analyst

There is no largest release that you can sign and check.
