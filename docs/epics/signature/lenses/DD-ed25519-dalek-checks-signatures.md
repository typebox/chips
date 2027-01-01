---
lens-of: DD-ed25519-dalek-checks-signatures
---
## Lens: why

Two good libraries can give two answers for one strange signature, because the standard leaves a
choice open. chips must be on the strict side, with its judge.

## Lens: engineer

Version 3.0 adds 10 crates to the build. Five of them run only while you make the build. The normal
`verify` of this crate is less strict than `verify_strict`, so do not replace one with the other.
The case `a-loose-signature` has the strange signature. Only the owner of a listed key can make one.

## Lens: business analyst

We changed a decision before anybody used it, because `ssh-keygen` gave another answer than our
first choice. That is what an outside tool is for.
