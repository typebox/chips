---
lens-of: RQ-python-tag-names-a-requirement
---
## Lens: why

A mistake in an id is easy to make and difficult to see. Without this rule, the test shows nothing
and nobody knows.

## Lens: engineer

pytest can refuse a marker with a name that it does not know. But it never looks at the string. Only
chips has the list.

## Lens: business analyst

When a requirement gets a new id, each test with the old one stops the list. So you find them all on
the same day.
