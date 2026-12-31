---
id: DD-gherkin-is-in-english
title: The Gherkin Is in English
---
chips knows only the English keywords of Gherkin, such as `Feature:` and `Given`. It refuses a file
that says it has another language.

**Why:** Gherkin has keywords in more than 70 languages, and they change. A list of them in chips is
code that must stay the same as another list. A clear "no" is better than half of an answer.
