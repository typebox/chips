---
lens-of: RQ-rust-tag-is-code
---
## Lens: why

A person who takes a test out of use often puts it in a comment. Then its tag must not count,
because nobody runs that test.

## Lens: engineer

A search for the text of a tag finds it in comments and strings too. A pattern for one line cannot
know that a string started ten lines before. A small reader from left to right can.

Rust has one more rule that we left out. In `'x'r"a"`, with no space, Rust takes the `r` as a part
of the character. It does the same after a string. Nobody writes this. The name `r#requirement` in
an attribute is the same as `requirement` for Rust, and chips finds no tag there. chips also reads a
first line such as `#!/usr/bin/env` as code.

A macro is code, so chips also sees a tag in it. This is right for a tool such as `proptest`, which
has its tests in a macro. But when nobody uses a macro of your own, chips still shows its test.

## Lens: business analyst

A test in a comment is like a page that somebody crossed out. You can still read it, but it promises
nothing.
