---
lens-of: RQ-dotnet-tests-are-in-three-places
---
## Lens: why

The code of other people can be in the repository too, for example below `vendor`. Its tests say
nothing about our requirements.

## Lens: engineer

Many .NET repositories have their projects in `src` and their tests in `test` or `tests`. chips does
not read a `.csproj` file, so it also shows a test in a file that no project uses.

A build puts files in the folders `bin` and `obj` of each project, and some of them end with `.cs`.
chips reads them too, because it does not know which program made a file.

## Lens: business analyst

When a team keeps its tests in another folder, chips does not see them. Then each requirement has a
line with only its id, and that is easy to see.
