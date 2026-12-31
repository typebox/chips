---
id: RQ-rust-parser-reads-the-same-tags
title: A Rust Parser Reads the Same Tags
---
`proc-macro2` and `syn` are parsers for Rust. When they can read a file and chips does not refuse
it, they see the same tags. The tags are on the same tests, on the same lines. This does not count
for a file with a letter directly after a character or a string, as in `'x'r`. It does not count for
`r#requirement` either.

**Check:** By hand. The judge compares them on random files, and on the source code of many public
crates.
