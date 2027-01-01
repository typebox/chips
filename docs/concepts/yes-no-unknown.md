---
concept: Yes, no and unknown
day: 0
---
"I do not know" is a third answer.

Many questions have more than two answers. A program can find a yes, find a no, or not be able to
look. When it has only `true` and `false`, the third answer must go into one of them, and then it is
a lie.

## An example

Is somebody at home? You ring the bell, and nobody comes. Perhaps nobody is there. Perhaps the bell
does not work.

## In chips

chips ends with 0 for yes, 1 for no, and 3 when it has no answer. Day 3 shows why: "the signature is
wrong" and "I cannot read the signature" are two different messages.

## Where else you meet it

A database has the value `NULL` for "unknown". In Rust, `Result<bool, Error>` has room for all three
answers.

**Days:** [day 0](../../days/00-the-empty-tool/README.md) and [day
3](../../days/03-is-this-signature-good/README.md)
