---
id: RQ-rust-tag-changes-nothing
title: A Rust Tag Changes Nothing
---
The crate `chips-tag` has the attribute `requirement`. Rust puts the function back as it was, so a
test with a tag does the same as without it. The crate needs no other crate, and it does not check
the id.

**Check:** By hand. The judge makes a package with such tests, and compares `cargo test` with and
without the tags.
