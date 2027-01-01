---
concept: Determinism
day: 24
---
The same input gives the same output, each time. Or it does not.

A program is **deterministic** when the same input always gives the same output. Then you can check
an old result: you do the work again and compare. When the output depends on chance, on the time or
on another computer, this does not work. Then you must write down what happened.

## An example

A recipe gives almost the same cake each time. A throw of dice does not. Nobody can check
yesterday's throw with a new one, so the players write down each number.

## In chips

All commands up to day 23 are deterministic, and the cases use that. The model of day 24 is not. So
chips keeps the exact request and the exact reply. To read the record again is deterministic:
`chips reply` always prints the same.

## Where else you meet it

A game can save the start number of its chance, and then it plays the same game again. A scientist
writes each measurement in a book, and never only the conclusion.

**Days:** [day 24](../../days/24-ask-a-model/README.md)
