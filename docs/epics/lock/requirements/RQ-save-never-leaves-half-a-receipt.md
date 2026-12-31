---
id: RQ-save-never-leaves-half-a-receipt
title: Save Never Leaves Half a Receipt
---
At each moment, `chips.lock/<id>.txt` has the full old receipt, or the full new one, or is not
there. This is also true when the disk is full or somebody stops chips in the middle. When chips
cannot write the file, it ends with 3, and the message starts with the path of the file.

After a stop, a file with a name that starts with a dot can stay in the lock. When chips ends by
itself, no such file stays. No case shows this. The judge tests it.
