---
lens-of: RQ-tag-is-for-each-scenario-below-it
---
## Lens: why

Gherkin works in this way, and the people who write scenarios know it. An answer that is not that of
their test runner is a wrong answer.

## Lens: engineer

A rule ends at the next `Rule:`, and its tags end there too. The tags of the feature go on. The
words `Ability:` and `Business Need:` mean the same as `Feature:`.

## Lens: business analyst

One tag at the top of a file ties all its scenarios to one promise. That is quick, but it can say
too much. Does each of them really test it?
