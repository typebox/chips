---
lens-of: RQ-gherkin-reads-the-same-tags
---
## Lens: why

The test runner reads the file with Gherkin. When chips sees a scenario that the runner does not
see, chips ties a promise to a test that never runs.

## Lens: engineer

The doc string is the difficult part. It starts only on the first line after a step that is not
empty and not a comment. In a description, `"""` is text. A file that Gherkin refuses gives no
verdict, so day 12 sees it.

## Lens: business analyst

The answer of chips and the report of your test tool are about the same tests.
