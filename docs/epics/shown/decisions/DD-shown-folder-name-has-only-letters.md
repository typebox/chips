---
id: DD-shown-folder-name-has-only-letters
title: The Name of the Folder Has Only Letters
---
The folder has the name `chips.byhand`, with no `-` in it. The first line of a file in it is
`by-hand: 1`.

**Why:** The full gate [refuses a folder that it does not
know](../../debt/requirements/RQ-full-gate-refuses-a-folder-it-does-not-know.md), when its name is
`chips.` and then only letters. A name with a `-` does not count there. Then an older full gate says
yes, and nobody sees that it did not read the folder. With only letters, it gives no answer. A build
that does not know a question must not say yes past it.

`chips.byhand` starts no question in the older gates. They ask for receipts, and a file by hand is
none.
