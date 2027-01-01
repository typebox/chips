---
concept: Test selection
day: 22
---
Start with the tests that a change can break.

A full run of all tests can take hours. **Test selection** compares a change with what each test ran
before, and chooses the tests that ran the changed parts. It can be wrong in two ways. A test too
many costs time. A test too few hides a mistake.

## An example

You change one recipe in a large kitchen. You do not taste each dish again. You taste those that use
this recipe. For that, you need a list of which dish uses which recipe, and the list must be of
today.

## In chips

On day 22, the traces are that list, and the diff is the change. chips names each requirement whose
tests ran a changed line. It also names each requirement with no current trace, because there it
cannot choose.

## Where else you meet it

Build tools use the same idea: they build again only what depends on a changed file.

**Days:** [day 22](../../days/22-what-does-this-change-touch/README.md)
