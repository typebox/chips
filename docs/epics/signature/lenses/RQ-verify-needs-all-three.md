---
lens-of: RQ-verify-needs-all-three
---
## Lens: why

A signature on another file, or for another purpose, is still a good signature. It only does not say
what you asked. A check that forgets one of the three can be cheated with a real signature.

## Lens: engineer

The purpose is in the signed bytes. When you copy it from the signature into your check, you must
still compare it with the purpose that the caller gave. The key in the signature file is only a
claim, until you find it in the list. Then check the signature with that key, and with no other one.

## Lens: business analyst

"Signed by Ana" is not enough. The full statement is: Ana, who is on our list, signed this exact
version, to say this exact thing.
