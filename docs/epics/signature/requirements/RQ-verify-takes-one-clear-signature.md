---
id: RQ-verify-takes-one-clear-signature
title: A Signature File Has One Clear Signature
---
The signature file has one SSH signature and nothing else. When a part of it is not as the format
says, there is no answer. This is the form that chips takes:

- the first line, one or more lines of base64 and the last line, with the line ends of Unix or
  Windows
- no `\r` without a `\n` after it, also not as the last byte of the file
- version 1, a key of the type `ssh-ed25519`, an empty reserved part, and the hash name `sha256` or
  `sha512`
- base64 with its `=` at the end where it needs them, with no space, no empty line and no unused bit
  that is 1
- no byte before, after or between the parts, also inside the texts of the key and of the signature

A signature file of more than 1 MiB has no answer.
