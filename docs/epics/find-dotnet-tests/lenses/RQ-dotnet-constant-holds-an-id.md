---
lens-of: RQ-dotnet-constant-holds-an-id
---
## Lens: why

A person writes an id wrong more easily than a name that the editor completes. So many teams keep
their ids in one class of constants.

## Lens: engineer

C# has long rules for which constant a name means: the class around it, `using` lines and other
packages. chips does not repeat them. When two constants with one name have different strings, it
refuses the tag.

There is a price. chips does not see a constant in a folder that it does not read, or one with the
type `System.String`. When another constant has the same name, chips takes that one. So give each id
its own name, and keep the constants with the tests.

A constant can be in another file, and that file can come later. So you need all constants before
you look at the first tag.

## Lens: business analyst

You can give each requirement a name in the code, in one file. When an id changes, one line changes.
