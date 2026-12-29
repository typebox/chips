---
lens-of: DD-signatures-are-ssh-signatures
---
## Lens: why

A new format would need new tools, new keys and new trust. Many people who write software already
have an SSH key, and they know how to keep it.

## Lens: engineer

The format is public, in the file `PROTOCOL.sshsig` of OpenSSH. It has a purpose in the signed
bytes, which plain signatures do not have. Git can sign commits in the same format.

## Lens: business analyst

There is no service to buy and no certificate to renew. The price: your organisation keeps the list
of signers itself, and must remove a person who leaves.
