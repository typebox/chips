---
lens-of: RQ-python-tag-on-a-class-is-for-each-test
---
## Lens: why

pytest reads a marker on a class in this way. If chips read it in another way, the same line would
mean two things.

## Lens: engineer

A class can get tests from another class, as in `class TestBack(TestFront):`. pytest runs them in
both classes. chips reads only the code in the class, so it does not show them for the second one.

A class can have thousands of tests and thousands of tags with the same id. So do not go through all
tags again for each test.

## Lens: business analyst

Be careful with a tag on a class. When somebody adds a test to the class later, it counts for the
promise too, and perhaps nobody looked at the promise.
