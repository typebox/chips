---
concept: Walk of a tree
day: 9
---
Visit each folder one time, and come back.

Folders in folders are a **tree**. To visit all of it, keep a list of the folders that you must
still visit. Take one from the list, look at its files, and add its folders to the list. Stop when
the list is empty. This ends, because a tree has no circle in it.

## An example

You look for a key in a house. You have a list of rooms. Each room can have doors to other rooms,
and you add them to the list.

## In chips

On day 9, chips walks the folder `docs`. It does not follow a link, because a link can go back to a
folder above it. Then the tree has a circle, and the walk never ends.

## Where else you meet it

A program that reads the web has the same problem, and the web is full of circles. So it remembers
each page that it has seen.

**Days:** [day 9](../../days/09-find-each-requirement/README.md)
