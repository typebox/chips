---
lens-of: RQ-signers-list-has-one-form
---
## Lens: why

The list says whom you trust. A line that chips does not understand can hold a limit, such as "only
until May". A tool that skips the line, or skips the limit, trusts too much.

## Lens: engineer

This is a part of the format of `allowed_signers` from OpenSSH, so `ssh-keygen` can read the same
file. chips refuses the options, the patterns such as `*`, and other types of keys. A person can
have two keys, on two lines with the same name.

## Lens: business analyst

One wrong line stops each check until somebody repairs the list. That is on purpose: the list is
short, and a mistake in it is a mistake about trust. One key for two people is a mistake too,
because then nobody knows who signed.
