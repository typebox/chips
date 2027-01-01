---
concept: Dynamic analysis
day: 21
---
Watch what a program does, and not only what its text says.

There are two ways to learn about a program. You can read its text, which is **static analysis**. Or
you can run it and watch, which is **dynamic analysis**. The text shows all that can happen, and
often more than that. A run shows only what happened this time, but that did happen.

## An example

A map shows each road to the sea. The dust on your car shows which road you took. The map does not
know your road, and the dust does not know the other roads.

## In chips

Days 11, 15, 16 and 17 read the text of tests and run nothing. Day 21 takes the report of a run. It
knows which lines the tests ran, with no knowledge of the language. But a line that did not run
today can run tomorrow, with another input.

## Where else you meet it

A profiler shows where a program is slow, and a debugger stops it in the middle. A compiler does the
other kind: it finds errors in a program that never ran.

**Days:** [day 21](../../days/21-which-lines-does-a-test-run/README.md)
