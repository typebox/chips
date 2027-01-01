---
concept: Stack
day: 17
---
The last one in is the first one out.

A **stack** is a pile: you put a thing on the top, and you take the top one first. It fits all that
opens and closes in order, such as brackets. A function that calls itself uses a stack too, the one
of the computer. That one is small, so a very deep text can stop the program.

## An example

Read `( [ ] )`. Put each open bracket on the pile. For each closed bracket, take the top one, and
the two must fit. At the end, the pile must be empty.

## In chips

On day 17, a string in Python can have code in it, with another string in that code. chips must come
back to the right place after each one. And no strange file may stop it, also when it has 100,000
open brackets.

## Where else you meet it

The Undo of your editor is a stack. So is the Back of your browser.

**Days:** [day 17](../../days/17-python-tests/README.md)
