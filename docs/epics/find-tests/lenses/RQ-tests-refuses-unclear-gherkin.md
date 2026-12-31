---
lens-of: RQ-tests-refuses-unclear-gherkin
---
## Lens: why

With one missing `"""`, half of a file can become text, and each scenario in it goes away. Then a
list without them looks fine. So chips says that it cannot read the file.

## Lens: engineer

The line of a language counts only before the feature. Gherkin tools do not agree about a `\r`
alone: for some of them it ends a line. Some editors on Windows write U+FEFF at the start of a file.

## Lens: business analyst

chips reads scenarios with English keywords only, for now. The text of a scenario can be in each
language.
