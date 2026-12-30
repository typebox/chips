---
id: RQ-signed-receipt-shows-what-was-signed
title: A Yes Shows Who Signed What
---
When the answer is yes, `chips verify-receipt` prints the line `signer: ` with the name as the list
has it, and one `\n`. Then it prints each byte of the receipt with no change, and it ends with 0.
