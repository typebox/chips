---
id: RQ-lock-has-one-file-for-each-receipt
title: The Lock Has One File for Each Receipt
---
The lock is the folder `chips.lock` in `<folder>`. `chips save <folder> <receipt>` puts the receipt
in the file `chips.lock/<id>.txt`, byte for byte. `<id>` is the id of the requirement in the
receipt. When there is no lock, chips makes the folder. When the file is there with other bytes, the
new receipt takes its place.
