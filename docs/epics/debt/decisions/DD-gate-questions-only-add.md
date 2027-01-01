---
id: DD-gate-questions-only-add
title: Gate Questions Only Add
---
The full gate asks each **gate question** in the build. A gate question has one folder, such as
`chips.debts`. It can add a finding or a line of a yes to a requirement. It cannot take away a
finding, and it does not see the findings of others. The debt is the first gate question.

A finding is the id of a requirement and a text, and the full gate writes the line. A finding with
an id that is not in the list still makes the answer no. Its line comes after all others. A line for
a yes with such an id is wrong, so it becomes a finding too.

The name of its folder is `chips.` and then one or more small letters from `a` to `z`. The rules of
the lock are also the rules for this name. So the gate question refuses a link, a file, and the same
name with a capital. The lines of more than one gate question come in the order of the list in the
build.

**Why:** Later days and other teams want to ask more before a release. When a gate question can only
add, a wrong one can never make a receipt or a waiver good. So you need not read each gate question
to trust a yes about the receipts. But with a gate question in the build, the full gate knows its
folder. So a yes about that folder is only as good as the gate question that reads it.
