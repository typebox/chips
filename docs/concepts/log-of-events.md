---
concept: Log of events
day: 12
---
The state is the sum of what happened.

You can store how things are now. Or you can store each event in order, and work out the state from
them. The second way is a **log of events**. A new event never changes an old one. It comes after
it.

## An example

Your bank does not store only "you have 50". It stores each payment, and 50 is the sum. So you can
also ask how much you had in May.

## In chips

The report of day 12 is such a log. A test starts, its steps end, and perhaps the test runs again.
chips reads the events in order, and works out the verdict.

## Where else you meet it

Git is a log of changes. Databases write a log first, and use it to repair themselves after they
stopped.

**Days:** [day 12](../../days/12-take-the-verdicts-of-a-run/README.md)
