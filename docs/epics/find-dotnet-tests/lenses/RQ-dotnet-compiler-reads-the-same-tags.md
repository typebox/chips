---
lens-of: RQ-dotnet-compiler-reads-the-same-tags
---
## Lens: why

The rules for strings are our own short words for the long rules of C#. A second reader finds the
place where they are not the same.

## Lens: engineer

Roslyn comes with the .NET SDK, and a small program can ask it for each attribute. chips does not
need it: it only needs to know what is code.

Roslyn refuses much that chips lets pass, such as a method with no end. This is not the work of
chips, because the compiler says it.

## Lens: business analyst

The people who make C# also make this judge. We cannot change its answer.
