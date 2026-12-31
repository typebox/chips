---
id: RQ-term-has-one-form
title: A Term Has One Form
---
Each file in `docs/dictionary` with a name that ends with `.md` is a term.
`docs/dictionary/README.md` is not a term. chips refuses each other file below `docs/dictionary`,
but it does not look at a name that starts with a dot.

A term starts with a header, from a first line `---` to the next line `---`. Exactly one line of it
starts with `term:`. After it come one or more spaces and the term. Spaces at the end do not count.
A tab before or after the term is a mistake. chips does not look at the other lines of the header.

The wrong words are in a paragraph that starts with `**Do not use:**` at the start of a line. After
it come a space or a line end, and one or more wrong words with a comma between them. The paragraph
can have more than one line, and it ends at an empty line or at the end of the file. A term can have
one such paragraph or none. After the header, chips refuses each line that starts with
`**Do not use` and goes on in another way. This is so in a block of code too.

A term or a wrong word is one or more words. [A Wrong Word Is a Whole
Word](RQ-wrong-word-is-a-whole-word.md) says what a word is. Only spaces, tabs or a line end are
between them. chips prints one space there. Line ends are those of Unix or Windows.

The file is a regular file in UTF-8, and it has at most 1 MiB.

A message about a term has the number of a line in three cases. It is 1 when the first line is not
`---`. It is the number of a line `term:` that is wrong or the second one. And it is the first line
of a paragraph with a mistake in its start or in its wrong words, or of the second such paragraph.
