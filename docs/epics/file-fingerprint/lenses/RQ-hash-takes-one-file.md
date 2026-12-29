---
lens-of: RQ-hash-takes-one-file
---
## Lens: why

One fingerprint for two files needs a fixed form for names and order. This command has no such form,
so it refuses, and does not guess.

## Lens: engineer

Use `chips hash-list` for one answer over many files. Call `chips hash` one time for each file when
you want one answer for each.

## Lens: business analyst

One file, one fingerprint. For a set of files, such as all the parts of a release, there is another
command.
