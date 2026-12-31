---
id: RQ-find-refuses-unclear-names
title: Find Refuses Unclear Names
---
chips refuses a file or a folder below `docs` when its name is not UTF-8 or has a control character.
These are U+0000 to U+001F and U+007F to U+009F. The message has the path of the folder that holds
it, and not the wrong name. One line is enough for each such folder. This is true for each file,
also for one that is not a document. chips does not look at a name that starts with a dot.

No case shows this, because Windows does not accept each of these names. The judge tests it.
