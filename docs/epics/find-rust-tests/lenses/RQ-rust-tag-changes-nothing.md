---
lens-of: RQ-rust-tag-changes-nothing
---
## Lens: why

Rust refuses an attribute that it does not know. So somebody must tell it that `requirement` is one,
and nothing more.

## Lens: engineer

This is a crate for `[dev-dependencies]`, so it is not in the program that you ship. chips checks
the ids, because only chips has the list.

## Lens: business analyst

The tag is only a mark for a reader. It cannot make a test pass.
