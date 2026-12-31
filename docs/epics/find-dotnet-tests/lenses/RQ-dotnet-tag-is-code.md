---
lens-of: RQ-dotnet-tag-is-code
---
## Lens: why

A person who takes a test out of use often puts it in a comment. Then its tag must not count,
because nobody runs that test.

## Lens: engineer

In Rust, a comment can have a comment in it. In C#, the first `*/` ends it. A line such as
`#region Bob's door` is a trap too: its `'` starts nothing.

chips does not know which names are set for `#if`. So it reads the code after `#if` and also the
code after `#else`, and it reads the code after `#if false`. It also refuses the file when a text
after `#if false` has a `'` with no end. Put a test that you do not want in a comment, or delete it.

We left out some forms that almost nobody writes. C# lets you write a letter of a name as `\u0046`,
and it says that `@Requirement` and `Requirement` are the same name. For chips, only `Requirement`
is the name of a tag.

## Lens: business analyst

A test in a comment is like a page that somebody crossed out. You can still read it, but it promises
nothing.
