---
id: RQ-rust-tests-are-in-three-places
title: Rust Tests Are in Three Places
---
chips looks in the folders `src`, `tests` and `crates` of `<folder>`, and in each folder below them.
It reads each file there with a name that ends with `.rs`, in lowercase. It does not look at a name
that starts with a dot. It does not open another file there, and it says nothing about it.

When one of the three is not there, it holds no tests. chips compares the names byte by byte. It
refuses `src`, `tests` or `crates` when it is there and is not a folder. A link that goes nowhere is
there, and it is not a folder.

chips refuses each link below these folders, and each name there that is not clear. The rules are
the same as those of `chips find` below `docs`. The three folders themselves can be links.
