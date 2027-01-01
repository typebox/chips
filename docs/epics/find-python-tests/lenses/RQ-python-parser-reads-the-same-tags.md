---
lens-of: RQ-python-parser-reads-the-same-tags
---
## Lens: why

The rules for strings and indentation are our own short words for the long rules of Python. A second
reader finds the place where they are not the same.

## Lens: engineer

`ast.parse` gives each function with its line and its decorators. chips does not use it, because
then each computer with chips would need Python too.

Python refuses much that chips lets pass, such as a `class` with nothing in it. This is not the work
of chips, because Python says it.

## Lens: business analyst

The people who make Python also make this judge. We cannot change its answer.
