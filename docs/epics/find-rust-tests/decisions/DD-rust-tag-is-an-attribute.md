---
id: DD-rust-tag-is-an-attribute
title: The Rust Tag Is an Attribute
---
In Rust, the tag of a test is an attribute, `#[requirement("RQ-one-door")]`. It is not a comment,
and not a part of the name of the test.

**Why:** An attribute is code, so Rust itself checks its form and its place. A comment can stay
behind when the test moves. A name such as `rq_one_door_opens` can hold only one id, and it changes
when the id changes.

**The price:** A package needs the small crate `chips-tag` for its tests.
