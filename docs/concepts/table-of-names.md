---
concept: Table of names
day: 16
---
First find what each name means, then use it.

A program uses a name at one place, and says what it means at another place. That place can come
later, or be in another file. So a reader goes through all the code two times. First it writes each
name and its meaning in a **table of names**. Then it looks up each use.

## An example

A book says "see the map on page 90". When you read only from the front to the back, you do not know
the map yet.

## In chips

On day 16, a tag can say `Rq.OneDoor`, and the id is in another file. chips reads the constants of
all files first.

## Where else you meet it

Each compiler has such a table, and it usually calls it a symbol table. Your editor uses one when
you ask it to go to the definition of a name.

**Days:** [day 16](../../days/16-dotnet-tests/README.md)
