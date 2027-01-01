---
concept: Hash function
day: 1
---
A short number that stands for a large file.

A **hash function** takes bytes of any length and gives a number of a fixed length. The same bytes
always give the same number. A good one has two more properties. One changed byte gives a number
that looks completely different. And nobody can find two inputs with the same number.

## An example

There are more files than numbers, so two files with the same number must exist. This is a
**collision**. It is like 13 people and 12 months: two of them have their birthday in the same
month. SHA-256 has 2^256 numbers, and nobody has found a collision yet.

## In chips

The fingerprint of day 1 is the number from SHA-256. All later days believe that two files with one
fingerprint are the same file.

## Where else you meet it

Git names each commit with a hash function. Many programs store such a number in place of a
password, with a function that is slow on purpose.

**Days:** [day 1](../../days/01-the-fingerprint-of-a-file/README.md)
