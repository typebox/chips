---
id: RQ-verdict-is-for-the-tests-of-today
title: A Verdict Is for the Tests of Today
---
A report has the full text of each file of Gherkin that the tool read. When this text is not the
text of the file today, byte for byte, each test in that file is `changed`. One U+FEFF at the start
of the file or of the text does not count.

The report names a file with its path from `<folder>`, and a `\` in it is a `/`. When the report has
no text for a file, each test in that file is `missing`.

In these two cases, the results in the report do not change the word.
