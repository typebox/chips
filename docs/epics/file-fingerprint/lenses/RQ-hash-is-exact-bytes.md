---
lens-of: RQ-hash-is-exact-bytes
---
## Lens: why

A fingerprint answers one question: is this the same file? When a tool tidies the file first, it
answers another question, and two different files can look the same.

## Lens: engineer

Git can change line ends when it checks out a file on Windows. Then the bytes are different, and so
is the fingerprint. Set the line ends in `.gitattributes` when two systems must agree.

## Lens: business analyst

"The same" means the same to the last character. A document that looks the same on the screen can
have another fingerprint, and that is correct: something in it changed.
