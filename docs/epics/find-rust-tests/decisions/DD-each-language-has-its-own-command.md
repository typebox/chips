---
id: DD-each-language-has-its-own-command
title: Each Language Has Its Own Command
---
`chips tests` reads Gherkin, and `chips rust-tests` reads Rust. Each one is a plugin with its own
list.

**Why:** A team can leave out the languages that it does not use. And `chips verdicts` compares the
list of `chips tests` with a report of Cucumber. A test in Rust is never in such a report, so it
would be "missing" there each time.

**The price:** A person who wants one list for all languages must put the lists together. From day
29, [`chips shown`](../../shown/README.md) does that when it says yes.
