---
id: RQ-dotnet-tests-takes-one-folder
title: .NET Tests Takes One Folder
---
`chips dotnet-tests` takes one folder, as `chips tests` does. With no folder, or with more than one,
it is a wrong command line. Then it ends with 2, and standard error shows
`chips dotnet-tests <folder>`.

`chips dotnet-tests --help` shows the same line on standard output and ends with 0.
