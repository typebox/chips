---
id: RQ-find-gives-the-same-list-on-each-computer
title: Find Gives the Same List on Each Computer
---
The same files give the same bytes on standard output on each computer. A path has `/` between its
parts, also on Windows. chips compares names byte by byte, so `Docs` is not `docs`, also where the
computer opens both. The order in which the computer gives the files changes nothing.
