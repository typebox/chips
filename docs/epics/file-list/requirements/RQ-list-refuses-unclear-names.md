---
id: RQ-list-refuses-unclear-names
title: The List Refuses an Unclear Name
---
`chips hash-list` refuses an empty name and a name that is not UTF-8. It also refuses a name with a
`\n`, a `\r` or a `\` in it. With such a name, the command line is wrong.

**Check:** Cases. The one for a name that is not UTF-8 runs only on Linux.
