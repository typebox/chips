---
concept: Interface
day: 1
---
A small promise between two parts of a program.

An **interface** says what one part of a program can ask from another part. It does not say how the
other part does its work. So you can write a new part, or put a better one in the place of an old
one, and the rest does not change.

## An example

A socket in the wall gives power to each thing with the right plug. The socket does not know if it
is a lamp or a radio.

## In chips

On day 1, `hash` is your first plugin. Each plugin has a name, a line for the help, and a way to
run. chips knows nothing else about it. So the later days add a plugin, and the old ones stay as
they are.

## Where else you meet it

A program can read a file, a disk and a network in the same way, because the system gives them one
interface. Browsers work with all websites for the same reason.

**Days:** [day 1](../../days/01-the-fingerprint-of-a-file/README.md)
