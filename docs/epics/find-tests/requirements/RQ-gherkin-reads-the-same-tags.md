---
id: RQ-gherkin-reads-the-same-tags
title: Gherkin Reads the Same Tags
---
When the parser of Gherkin reads a file, chips has two choices. It sees the same scenarios, on the
same lines and with the same tags, or it refuses the file. So a tag or a scenario counts only where
Gherkin sees one. In a comment, a description, a step, a table or a doc string, it is only text.

chips does not look for each mistake that Gherkin refuses.
