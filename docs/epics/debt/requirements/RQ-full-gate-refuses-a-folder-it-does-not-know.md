---
id: RQ-full-gate-refuses-a-folder-it-does-not-know
title: The Full Gate Refuses a Folder It Does Not Know
---
The full gate looks at each folder and each link in `<folder>` with a name of chips. Such a name is
`chips.` and then one or more letters from `a` to `z`, and no more. It knows `chips.lock` and
`chips.waivers`, and the folder of each gate question that is in the build. It refuses each other
one, with a line that starts with the name, `:` and a space.

Here a capital is the same as a small letter. But a name that differs from a known one only in
capitals has only the line from the rules for that folder. A regular file is no folder, so the full
gate does not refuse a program with the name `chips.exe`. It refuses a link with that name.
