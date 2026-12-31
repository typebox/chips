---
lens-of: RQ-dotnet-tag-names-a-requirement
---
## Lens: why

A mistake in an id is easy to make and difficult to see. Without this rule, the test shows nothing
and nobody knows.

## Lens: engineer

The compiler of C# finds a mistake in the name of a constant. But it does not know if the string in
the constant is a requirement. Only chips has the list.

## Lens: business analyst

When a requirement gets a new id, each test with the old one stops the list. With constants, you
correct it in one place.
