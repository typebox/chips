---
id: RQ-tests-are-below-features
title: Tests Are Below Features
---
chips reads each file with a name that ends with `.feature`, in lowercase, in the folder `features`
of `<folder>` and in each folder below it. It does not look at a name that starts with a dot. It
does not open another file there, and it says nothing about it.

When there is no `features` in `<folder>`, there are no tests. chips compares the name byte by byte,
so `Features` is not `features`. chips refuses a `features` that is not a folder.
