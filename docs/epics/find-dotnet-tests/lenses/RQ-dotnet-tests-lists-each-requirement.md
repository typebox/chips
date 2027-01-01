---
lens-of: RQ-dotnet-tests-lists-each-requirement
---
## Lens: why

The list has the form of `chips tests` and `chips rust-tests`. So a person who can read one can read
all of them.

## Lens: engineer

[A .NET Tag Is on a Test](../requirements/RQ-dotnet-tag-is-on-a-test.md) says exactly which word
this is. In `Opens<T>(T x)` it is the `T` before the `(`, and most tests have all of this on one
line.

## Lens: business analyst

You see for each promise which tests in C# have its tag, and which promises have no such test. The
list does not say if a test runs.
