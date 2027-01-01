---
lens-of: RQ-python-tag-has-one-form
---
## Lens: why

A tag that chips does not understand is a mistake in the file. If chips said nothing, the person
would think that the test counts.

## Lens: engineer

A marker can be in many places for pytest. `pytestmark` marks a full file, and
`pytest.param(1, marks=pytest.mark.requirement("RQ-one-door"))` marks one value of a test. chips
does not read these. So it says this, and nobody thinks that they count. It also refuses
`needs = pytest.mark.requirement`, because chips does not know later what `@needs("RQ-one-door")`
means. In code that is no test, `exam.mark.requirement` is wrong too. Write `exam.mark` in a
variable first.

A `,` after the string is right, because each call in Python can end with one.

## Lens: business analyst

Each tag names one requirement. So a person can search for the id, and finds each test of it.
