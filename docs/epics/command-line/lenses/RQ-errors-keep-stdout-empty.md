---
lens-of: RQ-errors-keep-stdout-empty
---
## Lens: why

Another program often reads the output. It must never take a message, or half of an answer, for an
answer.

## Lens: engineer

You can save standard output to a file or send it to the next tool, and show standard error to a
person. Check the exit code too: an empty file is not an answer.

## Lens: business analyst

You get a full answer or no answer. A part of a result never goes into a report by accident.
