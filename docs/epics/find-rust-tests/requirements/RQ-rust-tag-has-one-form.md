---
id: RQ-rust-tag-has-one-form
title: A Rust Tag Has One Form
---
An attribute starts with `#`, perhaps `!`, and `[`. It ends with the `]` that belongs to that `[`,
and only `[` and `]` in code count for this. First in it comes its name: one or more words with `::`
between them, and perhaps a `::` before the first one.

A tag is an attribute with `requirement` as the last word of its name. After the name come `(`, a
string and `)`, and nothing more. The string starts with `"` and has no `\` in it. Examples are
`#[requirement("RQ-one-door")]` and `#[chips_tag::requirement("RQ-one-door")]`.

chips refuses a tag with another form, such as `#[requirement]`, one with two strings, or one with a
raw string. The wrong line is the one with its `#`. An attribute that does not end is wrong too, on
the line with its `#`. chips does not look for a tag in another attribute. An attribute with no
name, such as `#[$m]` in a macro, is no tag and no mistake.

`#![requirement("RQ-one-door")]`, with a `!`, is for the thing around it, and not for a test. chips
refuses it, also with a wrong form, on the line with its `#`.
