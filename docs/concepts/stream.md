---
concept: Stream
day: 1
---
Work on data in small parts, so that its size does not matter.

A program can read a full file into memory, and then work on it. Or it can read one small part, work
on it, and forget it. The second way is a **stream**. The program then needs the same memory for a
small file and for a very large one.

## An example

You want the sum of a million numbers. You need not remember all of them. You need only the sum
until now, and the next number.

## In chips

On day 1, chips takes the fingerprint of a file of 1 GiB with less than 64 MiB of memory. This works
because a hash function needs only its state until now, and the next bytes.

## Where else you meet it

A video starts before all of it has arrived. A pipe between two commands, such as `sort | uniq`, is
a stream too.

**Days:** [day 1](../../days/01-the-fingerprint-of-a-file/README.md)
