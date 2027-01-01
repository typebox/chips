---
id: RQ-python-tests-takes-one-folder
title: Python Tests Takes One Folder
---
`chips python-tests` takes one folder, as `chips tests` does. With no folder, or with more than one,
it is a wrong command line. Then it ends with 2, and standard error shows
`chips python-tests <folder>`.

`chips python-tests --help` shows the same line on standard output and ends with 0.
