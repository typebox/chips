---
lens-of: RQ-chips-never-takes-a-private-key
---
## Lens: why

Who has the private key can sign as that person. A tool that never sees it cannot lose it.

## Lens: engineer

You sign with `ssh-keygen -Y sign`, or with an agent that works with it. chips starts its work after
that.

## Lens: business analyst

Nobody has to give a secret to chips. chips cannot sign for a person, because it never has the key.
