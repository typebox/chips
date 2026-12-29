---
lens-of: RQ-unknown-command-is-refused
---
## Lens: why

A tool that ignores a word it does not know looks as if all is well. A spelling error in a pipeline
could then switch a check off, and nobody would see it.

## Lens: engineer

The list of commands depends on the plugins in the build. The same command line can be right in one
build and wrong in the next one.

## Lens: business analyst

A step with a typing error stops the work. It does not pass in silence. The same is true when a
feature is not part of your build.
