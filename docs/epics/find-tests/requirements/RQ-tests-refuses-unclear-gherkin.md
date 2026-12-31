---
id: RQ-tests-refuses-unclear-gherkin
title: Tests Refuses Unclear Gherkin
---
chips refuses a file of Gherkin for one of these reasons, and it names the first wrong line:

- There is text before the feature.
- A comment before the feature has the form `# language: <word>`, and the word is not `en`. It has
  only the letters `a` to `z` and `A` to `Z`, `-` and `_`. Whitespace can be before and after `#`,
  `language`, `:` and the word.
- A tag has whitespace in it, such as `@one door`. Spaces and tabs at its end are not a part of it.
- A doc string does not end. The wrong line is the one that starts it.
- A line has a `\r` that is not a part of `\r\n`.

chips also refuses a file that is larger than 1 MiB or not UTF-8. Then there is no line to name. A
U+FEFF at the start of the file is not a part of the text.
