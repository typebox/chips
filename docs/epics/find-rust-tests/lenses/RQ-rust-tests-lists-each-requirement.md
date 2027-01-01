---
lens-of: RQ-rust-tests-lists-each-requirement
---
## Lens: why

The list has the form of `chips tests`, so a person who can read one can read the other.

## Lens: engineer

The line of `fn` is the one that a person looks for: it has the name of the test. The tag can be
some lines above it. Two tests can start on one line, and then they give one line of the list.

## Lens: business analyst

Each line with only an id is a promise whose tag is on no test in Rust. Perhaps a scenario shows it:
look in the list of `chips tests` too.
