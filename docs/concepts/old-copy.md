---
concept: Old copy
day: 8
---
How do you know that a result is still good?

When work is slow, you keep the result. This is a **cache**. Then you need to know when the result
is too old. You can look at the date, or you can look at the content. A date changes when nothing
else did, and it can stay the same when the content changes. A fingerprint of the content does
neither.

## An example

A list of prices hangs on the wall. To know if it is still right, its date helps only a little. You
must compare it with the prices of today.

## In chips

A receipt keeps a result: the verdict that a person typed for one requirement and one build. On day
8, chips compares the fingerprints in it with the files of today, and never looks at a date.

## Where else you meet it

The tool `make` compares dates, so a changed clock can confuse it. Newer build tools, such as Bazel,
compare fingerprints.

**Days:** [day 8](../../days/08-is-it-still-true/README.md)
