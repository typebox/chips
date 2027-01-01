---
concept: Domain separation
day: 7
---
Say what a signature is for.

A signature says that a person agreed to some bytes. But the same bytes can mean two things at two
places. So put the purpose into the signature too. This is **domain separation**: a signature for
one purpose is worth nothing for another one.

## An example

Your name below "I have read this" must not count as your name below "I want to buy this".

## In chips

On day 7, a receipt needs a signature for the purpose `chips-receipt`. A signature for `git` under
the same bytes is a no.

## Where else you meet it

Protocols such as TLS put a fixed text before the bytes that they sign, for the same reason.

**Days:** [day 7](../../days/07-sign-the-receipt/README.md)
