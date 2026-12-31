---
id: RQ-lock-has-one-clear-name
title: The Lock Has One Clear Name
---
chips refuses a `<folder>` that holds a name such as `Chips.lock`: `chips.lock` with one or more
capitals. The message starts with that name, a colon and a space. It also refuses a `chips.lock`
that is not a folder, with a message that starts with `chips.lock: `. In both cases it ends with 3,
and it still looks at the rest as [Save Names Each Unclear File](RQ-save-names-each-unclear-file.md)
says.
