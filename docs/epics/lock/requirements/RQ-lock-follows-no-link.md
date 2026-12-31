---
id: RQ-lock-follows-no-link
title: The Lock Follows No Link
---
chips refuses a `chips.lock` that is a link, and each link in it. It also refuses each file in the
lock that is not a regular file. It refuses each name that is not UTF-8 or has a control character.
The path of a link is its own path. For an unclear name, the path is `chips.lock`. chips does not
look at a name that starts with a dot, so such a name is no error.

No case shows this, because Git does not make links on each computer. The judge tests it.
