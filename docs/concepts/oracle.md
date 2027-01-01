---
concept: Oracle
day: 2
---
Who says what the right answer is?

A test needs the right answer, to compare. The thing that knows the right answer is the **oracle**.
It must not be your own program, because your program agrees with its own mistakes.

## An example

You write a new program that sorts. Give 1000 random lists to your program and to the `sort` of your
system. Each difference is a mistake in one of the two.

## In chips

Each day names an outside tool, such as `sha256sum` or `ssh-keygen`. It knows nothing about chips.
In this repository we call it the judge.

## Where else you meet it

People test a new compiler in this way: two compilers get the same random program, and both results
must do the same.

**Days:** [day 2](../../days/02-one-fingerprint-for-many-files/README.md)
