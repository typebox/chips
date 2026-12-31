---
id: RQ-words-agrees-with-common-tools
title: Common Tools Find the Same Words
---
For each wrong word that has one word and that chips names, `grep -niw` finds the word on the same
line of the same file. For this, `grep` must know that the text is UTF-8. Only a word next to a `_`,
a `ª`, a `º` or an address is different, because these are parts of a word for `grep`. For the
documents of this repository, chips finds the same words as a search in the text that a parser of
Markdown gives.

**Check:** By hand. The judge asks `grep` for random documents, and the parser `pulldown-cmark` for
our own.
