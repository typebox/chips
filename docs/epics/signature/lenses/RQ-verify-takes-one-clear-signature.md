---
lens-of: RQ-verify-takes-one-clear-signature
---
## Lens: why

A file that chips cannot read in full can hold something that a person does not see. "I cannot read
this" is then the honest answer. It is not a bad signature, because chips does not know what it is.

## Lens: engineer

Read each length before you use it: a wrong file can give a length that is larger than the file. A
wrong file must give 3, and never a crash. `ssh-keygen` accepts text after the last line, and chips
does not.

## Lens: business analyst

A file that chips cannot read gives "we do not know", and not "Ana did not sign". Ask for the file
again before you ask the person.
