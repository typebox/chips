---
id: DD-receipt-signature-has-its-own-file
title: The Signature Has Its Own File
---
The signature of a receipt is in a file next to the receipt. It is not in the receipt.

**Why:** A file cannot hold a signature of all its own bytes. If the signature were in it, each tool
would first have to take it out, and two tools could do that in two ways. With two files, the signed
bytes are the stored bytes. `ssh-keygen` makes the second file and can check it with no other tool.
