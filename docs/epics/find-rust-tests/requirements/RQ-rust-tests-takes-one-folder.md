---
id: RQ-rust-tests-takes-one-folder
title: Rust Tests Takes One Folder
---
`chips rust-tests` takes one folder, as `chips tests` does. With no folder, or with more than one,
it is a wrong command line. Then it ends with 2, and standard error shows
`chips rust-tests <folder>`.

`chips rust-tests --help` shows the same line on standard output and ends with 0.
