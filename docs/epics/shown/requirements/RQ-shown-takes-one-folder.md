---
id: RQ-shown-takes-one-folder
title: Shown Takes One Folder
---
`chips shown` takes the name of exactly one folder, as
[`chips find`](../../find-requirements/requirements/RQ-find-takes-one-folder.md) does. With another
number of words it is a wrong command line. Then it ends with 2, and standard error shows
`chips shown <folder>`.

There is one exception: `chips shown --help`. It shows the usage on standard output and ends with 0.
So a folder with the name `--help` needs a path, such as `./--help`.
