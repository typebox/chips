---
lens-of: RQ-save-with-no-change-writes-nothing
---
## Lens: why

You can run the same script two times, and nothing moves. A change in the lock then always means
something.

## Lens: engineer

Compare first, and write after. To write the same bytes again is not the same: the date of the file
changes, and other tools start their work again.

## Lens: business analyst

When the lock did not change, there is nothing new to look at.
