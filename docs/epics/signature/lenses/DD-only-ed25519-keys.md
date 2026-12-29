---
lens-of: DD-only-ed25519-keys
---
## Lens: why

Each type of key is more code that must be right. One type is enough to say who signed, and
`ssh-keygen` makes it in a second.

## Lens: engineer

RSA, ECDSA and the types for hardware keys, which start with `sk-`, give exit code 3. A later day
can add a type, with its own cases.

## Lens: business analyst

A person with only an old RSA key needs a new key for this. Plan this step before you ask people to
sign.
