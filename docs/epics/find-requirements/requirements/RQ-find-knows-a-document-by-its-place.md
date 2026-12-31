---
id: RQ-find-knows-a-document-by-its-place
title: The Place Says What a Document Is
---
A document is a file with a name that ends with `.md`, in lowercase. Its place says what it is. The
nearest folder above it with one of these names decides:

- `requirements`: a requirement
- `decisions`: a decision
- `lenses`: a lens

chips does not open any other file, and it says nothing about it. But chips refuses a file that is
in none of these folders when its name starts with `RQ-` or `DD-` and ends with `.md`. Only the
folders between `docs` and the file count.
