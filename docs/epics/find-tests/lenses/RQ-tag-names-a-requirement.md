---
lens-of: RQ-tag-names-a-requirement
---
## Lens: why

A spelling mistake in a tag cuts the tie between a test and its promise. Nobody sees that, because
the test still passes. So a tag that names nothing must make noise.

## Lens: engineer

`@rq-one-door` and `@RQ-One-Door` are mistakes, and not tags of another kind. A tag ends at the next
`@` or at the end of the line. So `@RQ-one-door#1` is one tag, and it names nothing.

## Lens: business analyst

When somebody deletes or renames a requirement, chips names each test that still points to it. Tags
such as `@slow` stay free for the team.
