---
lens-of: RQ-rust-tests-are-in-three-places
---
## Lens: why

The code of other people can be in the repository too, for example below `vendor`. The result of a
build, below `target`, can hold code that a program wrote. Their tests say nothing about our
requirements.

## Lens: engineer

`src` and `tests` are the folders where Cargo looks for the tests of a package. A repository with
many packages often has them in `crates`. chips does not read `Cargo.toml`, so it also shows a test
in a file that no `mod` line names.

When somebody builds one package of `crates` on its own, Cargo can put a folder `target` in it.
chips reads that folder too, because it does not know which program made a file. So build from the
root of the repository, or delete that folder.

## Lens: business analyst

When a team keeps its code in another folder, chips does not see it. Then each requirement has a
line with only its id, and that is easy to see.
