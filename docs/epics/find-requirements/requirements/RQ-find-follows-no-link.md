---
id: RQ-find-follows-no-link
title: Find Follows No Link
---
chips refuses each link below `docs`: a symbolic link, and on Windows a junction too. It names the
path of the link. chips does not look at a link with a name that starts with a dot. `<folder>` and
its `docs` can be links.

No case shows this, because Git does not make links on each computer. The judge tests it.
