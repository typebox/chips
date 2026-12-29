---
id: RQ-yaml-reads-the-same-header
title: YAML Reads the Same Header
---
For each header that chips accepts, a YAML reader finds the same id and the same title as text. So
chips refuses a title that is empty, or that:

- starts or ends with a space, or ends with a `:`
- starts with one of these: `- ? : , [ ] { } # & * ! | > ' " % @` or a backtick
- has a `:` with a space after it, or a `#` with a space before it
- has a control character in it, or U+2028, U+2029, U+FEFF, U+FFFE or U+FFFF
