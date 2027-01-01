---
lens-of: RQ-python-statement-has-its-space
---
## Lens: why

In Python, no `{` and `}` say what is in a class. Only the space at the start of the line does. So
chips must count it.

## Lens: engineer

Python itself refuses a file where tabs and spaces do not fit together, or where a line goes back to
a width that nobody used. chips does not, because Python says it on the first run.

A `(` with no end would make one statement from the rest of the file, and all its tests would be
lost. So chips refuses this file.

You do not need to go up for each statement. Keep a list of the statements that the last one is in,
and take away all that are not smaller.

## Lens: business analyst

The code looks like a document with headings: what is further to the right belongs to the line above
it.
