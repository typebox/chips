---
id: RQ-find-names-each-wrong-file
title: Find Names Each Wrong File
---
When chips refuses one or more files below `docs`, there is no list and chips ends with 3. For each
such file, standard error has a line that starts with its path. The path has the form of the list.
After it come `:`, a space and a reason, or `:<line>:`, a space and a reason when `chips read` names
a line.

chips also refuses `docs`, or a folder below it, when it cannot read that folder. The path of `docs`
itself is `docs`. The lines are in the order of the bytes of the paths.
