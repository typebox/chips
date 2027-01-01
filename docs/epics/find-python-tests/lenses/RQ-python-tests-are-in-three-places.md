---
lens-of: RQ-python-tests-are-in-three-places
---
## Lens: why

The code of other people can be in the repository too, for example in a folder `venv` with all
packages. Their tests say nothing about our requirements.

## Lens: engineer

Many projects have their tests in a folder `tests`, and some have them next to the code in `src`.
Some projects have a folder with the name of the package and no `src`. chips does not see the tests
in it.

## Lens: business analyst

When a team keeps its tests in another folder, chips does not see them. Then each requirement has a
line with only its id, and that is easy to see.
