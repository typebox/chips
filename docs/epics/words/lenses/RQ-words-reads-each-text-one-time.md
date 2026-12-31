---
lens-of: RQ-words-reads-each-text-one-time
---
## Lens: why

People stop using a tool that sometimes needs a minute, and they do not look for the reason. A file
that somebody made to be slow must not stop a pipeline.

## Lens: engineer

The easy way starts again at each word of the text, and goes forward as long as the words fit. With
a wrong word `a a a … b` and a text `a a a …`, this is the full length each time. There are
well-known ways to look for many words in one walk, such as the one of Aho and Corasick.

## Lens: business analyst

You can run the check for each change, because you know how long it takes.
