---
concept: Proof and test
day: 2
---
A test shows one example. A proof is about all of them.

A test says: for this input, the answer is right. A **proof** says: for each input, the answer is
right. Some proof tools change a program into a large formula. Then they look for an input that
makes the statement false. When there is none, you have a proof.

## An example

Is `x * x` never less than 0 for a whole number of 32 bits? You can test 5 and -3, and all is good.
A proof tool gives you 46341: its square is too large for 32 bits, and the result can become
negative.

## In chips

The tool Kani proves the small steps of the core, for each input up to a set size. The cases do the
rest, because a proof of the full program needs too much time.

## Where else you meet it

Proof tools look at the code of trains, processors and cryptography. There one rare input can cost
lives or a lot of money.

**Days:** [day 2](../../days/02-one-fingerprint-for-many-files/README.md), [day
4](../../days/04-read-a-requirement/README.md), [day
5](../../days/05-an-item-of-evidence/README.md), [day 6](../../days/06-the-receipt/README.md) and
[day 8](../../days/08-is-it-still-true/README.md)
