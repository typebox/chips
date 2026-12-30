---
lens-of: RQ-receipt-reads-only-exact-evidence
---
## Lens: why

Two readers must never find two different verdicts in one file. A reader that repairs a file opens
the door for that.

## Lens: engineer

Do not cut spaces, and do not accept `\r\n`. The function `next_line` of day 4 accepts both kinds of
line end, so it is not enough here. A last line with no `\n` is wrong too.

## Lens: business analyst

When somebody breaks the form of the evidence, chips gives an error. chips cannot see a change that
keeps the form, such as `fail` to `pass`. The signature of day 7 is for that.
