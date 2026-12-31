---
lens-of: DD-dotnet-attribute-has-no-package
---
## Lens: why

In Rust, only a crate of its own can add an attribute, so there we had no choice. In C#, a class is
enough.

## Lens: engineer

With `AttributeTargets.Method`, the compiler refuses the tag on a class. With
`AllowMultiple = true`, a test can have more than one.

The class can be in one file that all test projects use.

## Lens: business analyst

Your team needs no approval for a new package to start with this.
