---
id: RQ-graph-finds-each-requirement
title: The Graph Finds Each Requirement Behind a Line
---
A requirement is in `requirements` for one or more of these reasons. `because` has each one that is
true, in this order:

- `document`: the file is the document of the requirement.
- `test`: the file has a test with the tag of the requirement. The line does not matter, because
  chips does not know where a test ends.
- `code`: a current trace of the requirement says that its tests ran this line.

With no such requirement, the list is empty and chips also ends with 0.
