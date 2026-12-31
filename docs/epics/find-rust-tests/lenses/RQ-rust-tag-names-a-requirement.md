---
lens-of: RQ-rust-tag-names-a-requirement
---
## Lens: why

A mistake in an id is easy to make and difficult to see. Without this rule, the test shows nothing
and nobody knows.

## Lens: engineer

This is one step more strict than Gherkin, where a tag such as `@slow` means nothing to chips. In
Rust, the name `requirement` already says what the tag is for.

## Lens: business analyst

When a requirement gets a new id, each test with the old one stops the list. So you find them all on
the same day.
