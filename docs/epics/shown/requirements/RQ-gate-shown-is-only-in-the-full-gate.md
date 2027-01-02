---
id: RQ-gate-shown-is-only-in-the-full-gate
title: Only the Full Gate Asks How
---
`chips gate`, `chips gate-with-waivers`, `chips chain` and `chips check-run` do not look at the
folder `chips.byhand`. They give the same answer with this folder and with no such folder, byte for
byte. This is also true when a file in it is wrong, or when `chips.byhand` is a file.

`chips approval` and `chips lost` do not look at it either. So a file by hand is not in the
fingerprint of the tests. When somebody deletes one, `chips lost` does not name it.

`chips shown` asks the question at each time, also when there is no folder.
