---
lens-of: RQ-dotnet-tag-is-on-a-test
---
## Lens: why

A tag on a method that no tool runs shows nothing. When a person deletes `[Fact]` by mistake, chips
tells them.

## Lens: engineer

These names are those of xUnit, NUnit, MSTest and TUnit. They also fit many attributes that a team
writes, such as `[WindowsFact]`. chips knows a test by its name only, so a tool with another name,
such as `[Property]`, makes no test for chips.

When the result of a method has a `(` in it, chips takes the word before that `(` for the line. This
is almost always the same line.

## Lens: business analyst

One tag is for one test. A tag on a full class would also count for each test that somebody adds
later, without a look at the promise.
