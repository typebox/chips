---
id: RQ-list-refuses-unclear-names
title: The List Refuses an Unclear Name
---
`chips hash-list` refuses an empty name and a name that is not UTF-8. It also refuses a name with a
`\n`, a `\r` or a `\` in it. With such a name, the command line is wrong.

**Check:** Cases, but the judge checks a line end and a name that is not UTF-8 by hand.
