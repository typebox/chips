---
lens-of: DD-gate-has-its-own-rule
---
## Lens: why

The part that says yes must be easy to find and easy to read.

## Lens: engineer

The plugin `gate` uses the crates of `find` and `lock`, so a build with the gate always has their
code. The full gate of day 19 takes findings from other plugins. When a folder such as `chips.debts`
has no plugin in the build, the full gate refuses that folder.

## Lens: business analyst

Two products with the same gate ask the same question.
