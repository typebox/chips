---
concept: Check and use
day: 7
---
A file can change between two looks.

A program checks a file, and then it opens the file again to use it. Between the two, somebody can
put another file there. Then the program uses something that it never checked. The English name is
**time of check to time of use**.

## An example

You look into a box, see a cake, and close the box. You turn around for a moment. Then you carry the
box to the party, and you say: "There is a cake in it, I looked."

## In chips

On days 7 and 8, chips opens each file one time and reads it one time. It checks the bytes that it
has in memory, and prints the same bytes.

## Where else you meet it

"Does the name exist? No? Then make the file" has the same mistake. So systems have one single step
for it: make the file, and fail when it exists.

**Days:** [day 7](../../days/07-sign-the-receipt/README.md) and [day
8](../../days/08-is-it-still-true/README.md)
