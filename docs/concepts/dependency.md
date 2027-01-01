---
concept: Dependency
day: 20
---
Say from which things an answer comes, and it ends when one of them changes.

An answer comes from some things: files, numbers, other answers. These are its **dependencies**.
When one of them changes, the answer is old. To end old answers is **invalidation**. The difficult
part is the list. When a thing is missing in it, an old answer stays alive. When the list has too
much, you do the work again for nothing.

## An example

A shop prints a menu with prices. The price of milk changes, and the menu is old. The price of paint
changes, and nothing happens. Somebody must know that the menu depends on the milk.

## In chips

On day 20, an approval depends on a requirement and on each file with a test of it. chips counts the
whole file, so it sometimes asks a person too often. The code behind the steps of a test is not in
the list, and the puzzle says so. Nor is a constant in another file that a tag uses.

## Where else you meet it

A spreadsheet knows which cells use a number, and it counts only those again. People say that this
is one of the two hard things in computer science.

**Days:** [day 20](../../days/20-the-approval/README.md)
