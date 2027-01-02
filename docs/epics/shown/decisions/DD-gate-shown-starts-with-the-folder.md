---
id: DD-gate-shown-starts-with-the-folder
title: The Folder Turns This Question On
---
A repository with no folder `chips.byhand` gets the older answers. With the folder, each requirement
needs a test or a file by hand.

**Why:** It is the same choice as for [the
approvals](../../approval/decisions/DD-approvals-start-with-the-folder.md). An older repository can
have many requirements with neither. A new chips must not stop their releases. But when a team
starts, it starts with all requirements, because "some" is not clear.

An empty folder counts too. If not, somebody deletes the last file by hand, and the question is gone
with it. Git does not keep an empty folder, so put a file `.keep` in it.

**The price:** A person who deletes the folder turns the question off. Then a yes has no line
`by hand` any more. But when the folder had only `.keep`, the yes looks the same as before. So the
review must look at each file that goes out of this folder.
