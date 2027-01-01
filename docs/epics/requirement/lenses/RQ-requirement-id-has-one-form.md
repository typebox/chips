---
lens-of: RQ-requirement-id-has-one-form
---
## Lens: why

People and tools copy an id into tests, file names and receipts. It must stay the same in all of
them.

## Lens: engineer

The id is also the name of a file. Some file systems do not see a difference between a capital and a
small letter, and `..` or `/` in a name can point to another folder. This form has none of them.
`chips read` does not compare the id with the name of the file. `chips find` of day 9 does.

## Lens: business analyst

The id is readable, so you know what a report is about without a look into a list of numbers.
