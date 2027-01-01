---
lens-of: RQ-verdict-is-for-the-tests-of-today
---
## Lens: why

The report of last week says nothing about the tests of today. Somebody can add one line to a file,
and then line 9 is another test.

## Lens: engineer

Start the test tool in `<folder>`, or it can write other paths. Compare the text before you look at
a line number. Read each file of Gherkin only one time, or it can change between the two reads.

## Lens: business analyst

chips does not see a change of the step code or of the build. But when a Gherkin file is not the one
in the report, its tests get the word `changed`. Run the tests again, and the word `changed` goes
away.
