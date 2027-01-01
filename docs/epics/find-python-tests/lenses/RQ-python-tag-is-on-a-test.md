---
lens-of: RQ-python-tag-is-on-a-test
---
## Lens: why

A tag on a function that no tool runs shows nothing. When a person writes `tset_opens` by mistake,
chips tells them.

## Lens: engineer

These are the names that pytest looks for when nobody changes its settings. It also runs each class
from `unittest.TestCase`, with each name. chips sees only the word `TestCase` in the statement. So
it does not know a class that gets it from another class of the team, such as
`class Doors(DoorBase):`. Call that one `DoorTestCase`.

A class with tests that other classes share, such as `class SharedDoorTests:`, is no test class. Put
the tags on the classes that use it, when they have a test of their own.

pytest has more rules. It looks only in files with a name such as `test_doors.py`, and not in a test
class with an `__init__`. chips does not check this, as it does not check in Rust if a `mod` line
names the file. Only the report of a run can say if somebody ran a test.

## Lens: business analyst

chips knows a test by its name. So a team that uses the usual names needs no settings.
