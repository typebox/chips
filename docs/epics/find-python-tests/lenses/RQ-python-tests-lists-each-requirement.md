---
lens-of: RQ-python-tests-lists-each-requirement
---
## Lens: why

The list has the form of `chips tests`, `chips rust-tests` and `chips dotnet-tests`. So a person who
can read one can read all of them.

## Lens: engineer

A test can get the same id from its own tag and from its class. Then it still has one line for this
id.

## Lens: business analyst

You see for each promise which tests in Python have its tag, and which promises have no such test.
The list does not say if a test runs.
