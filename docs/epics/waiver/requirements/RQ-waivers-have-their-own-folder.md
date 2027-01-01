---
id: RQ-waivers-have-their-own-folder
title: Waivers Have Their Own Folder
---
The waivers are in the folder `chips.waivers` in `<folder>`. The waiver for a requirement is
`chips.waivers/<id>.txt`, and its signature is `chips.waivers/<id>.txt.sig`.

The rules for this folder, its name and the names in it are those of the lock for `chips save`. Read
`chips.waivers` for `chips.lock`, and a waiver for a receipt. So chips refuses a waiver for another
id than that of its name, with a line that has no number. It also refuses a waiver for a requirement
that is not in the list. When there is no such folder, there is no waiver, and that is no error.
