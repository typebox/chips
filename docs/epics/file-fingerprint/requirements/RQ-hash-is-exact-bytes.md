---
id: RQ-hash-is-exact-bytes
title: A Fingerprint Is the SHA-256 of the Exact Bytes
---
`chips hash <file>` prints the SHA-256 of the bytes of the file as they are. It prints 64 characters
from `0` to `9` and `a` to `f`, and one line end. It hashes the bytes with no change, also in the
line ends.
