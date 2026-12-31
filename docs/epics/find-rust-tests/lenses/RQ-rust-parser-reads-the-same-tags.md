---
lens-of: RQ-rust-parser-reads-the-same-tags
---
## Lens: why

The rules for comments and strings are our own short words for the long rules of Rust. A second
reader finds the place where they are not the same.

## Lens: engineer

Many tools for Rust use these two crates, so many people tested them. chips does not need them: it
only needs to know what is code, and a reader for that is short.

The parser refuses much that chips lets pass, such as a function with no end. This is not the work
of chips, because the compiler says it.

## Lens: business analyst

You do not have to trust our reading of the language. The check says that a well-known tool reads it
in the same way.
