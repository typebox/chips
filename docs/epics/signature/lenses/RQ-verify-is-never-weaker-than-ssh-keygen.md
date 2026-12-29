---
lens-of: RQ-verify-is-never-weaker-than-ssh-keygen
---
## Lens: why

An error that refuses too much costs time. An error that accepts too much costs trust, and nobody
sees it. So the two errors do not have the same weight.

## Lens: engineer

The other direction is not promised: chips can refuse what `ssh-keygen` accepts, such as text after
the signature. When you see a difference, first ask which of the two said yes.

## Lens: business analyst

chips is not the only witness. You can ask a common tool from another team about each yes. It must
say yes too. When it does not, that is an error in chips.
