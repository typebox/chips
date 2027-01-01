---
concept: Invariant
day: 6
---
A statement that is true each time you look.

An **invariant** is a statement about your data that is always true. Check it at the one place where
the data is made. Then all later code can believe it, and need not check it again.

## An example

In a bank, each transfer takes money from one account and gives it to another one. The sum of all
accounts stays the same. When the sum is wrong, somebody made a mistake.

## In chips

On day 6, chips writes a receipt only when the requirement, the build and the verdict agree. So "a
receipt never has the verdict `fail`" is an invariant of chips.

## Where else you meet it

In Rust, a type can hold an invariant. A `String` is always correct UTF-8, because there is no safe
way to make one that is not.

**Days:** [day 6](../../days/06-the-receipt/README.md)
