---
id: DD-header-is-a-small-part-of-yaml
title: The Header Is a Small Part of YAML
---
The header of a document is YAML, but chips accepts only a small part of it. Our own code reads that
part. The core does not use a YAML crate.

**Why:** YAML has many ways to write one value, and its readers do not always agree. A small part
has one way. A crate for all of YAML would be more code to trust than the rest of the reader.
