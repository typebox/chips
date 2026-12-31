---
id: RQ-rust-tag-is-on-a-test
title: A Rust Tag Is on a Test
---
A tag belongs to the function after it. Between them can be only other attributes, whitespace,
comments, and these words before `fn`: `pub`, `async`, `const`, `unsafe`, `safe` and `extern`. After
`pub`, there can be a part in `(` and `)`, with only words and `::` in it. After `extern`, there can
be a string. chips does not check the order of these parts, because Rust does.

The function is a test when it has an attribute with a name whose last word ends with `test`.
Examples are `#[test]`, `#[tokio::test]` and `#[rstest]`. This attribute can be before the tag or
after it, and it can have more in it, as in `#[tokio::test(start_paused = true)]`.

chips refuses a tag with no test after it, on the line with the `#` of the tag. So a tag on a
module, a type or a function that is no test is wrong. An attribute with a `!`, such as
`#![allow(dead_code)]`, does not belong to the function after it. So it cannot be between a tag and
its test.
