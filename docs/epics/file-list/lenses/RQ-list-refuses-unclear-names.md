---
lens-of: RQ-list-refuses-unclear-names
---
## Lens: why

A line end in a name can look like one more line of the list. A person who reads the list would then
see a file that does not exist.

## Lens: engineer

Write `/` between folders, on Windows too. When you make the names with a script, look for a `\` or
a line end that came in by accident.

## Lens: business analyst

chips refuses some file names, and says so before it reads a file. Rename the file. This is rare,
and it keeps the list clear for each reader.
