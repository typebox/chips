---
concept: Pure function
day: 13
---
The same input always gives the same answer.

A **pure function** uses only its input, and it changes nothing else. It does not ask the clock, the
network or a random number. So you can run it again and get the same answer, and a test for it is
easy.

## An example

"How many days are between these two dates?" is pure. "How many days until my birthday?" is not,
because the answer changes each night.

## In chips

On day 13, the gate depends only on the files that you name. So another person can ask the same
question a year later, and get the same answer.

## Where else you meet it

A table in a spreadsheet works in this way. Build systems can use an old result only when the build
is pure.

**Days:** [day 13](../../days/13-the-gate/README.md)
