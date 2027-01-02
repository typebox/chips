---
id: RQ-shown-agrees-with-the-older-commands
title: The Older Commands Agree With Shown
---
Take the output of `chips tests`, `chips rust-tests`, `chips dotnet-tests` and `chips python-tests`,
one after the other. Leave out each line with only an id. When `chips shown` says yes, its lines
with a test are these lines, in the order of the ids. When it says no, the ids in its lines are
those that are in none of these lines and have no file by hand.

**Check:** Cases. The judge compares chips with the four commands on many random repositories, and
with a second program. It also compares the lines for unclear files with those of `chips find` and
`chips approval`.
