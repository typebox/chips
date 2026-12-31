---
lens-of: DD-gate-has-its-own-rule
---
## Lens: why

The part that says yes must be easy to find and easy to read.

## Lens: engineer

The plugin `gate` uses the crates of `find` and `lock`, so a build with the gate always has their
code. A later day can need findings from another plugin. Then it must say what the gate does when
that plugin is not in the build.

## Lens: business analyst

Two products with the same gate ask the same question.
