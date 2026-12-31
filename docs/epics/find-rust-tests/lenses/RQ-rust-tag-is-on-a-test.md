---
lens-of: RQ-rust-tag-is-on-a-test
---
## Lens: why

A tag on a function that no tool runs shows nothing. When a person deletes the line `#[test]` by
mistake, chips tells them.

## Lens: engineer

chips knows a test by its name only, because the attribute comes from a macro and chips runs no
macro. A tool with another name, such as `#[quickcheck]`, is no test for chips. Write `#[test]` and
call the tool in the function. This is also true for `#[test_case]`: put the tag on a function with
`#[test]` that calls the other one.

chips also lists a test with `#[ignore]` or `#[cfg(windows)]`. Only the report of a run can say if
somebody ran it.

## Lens: business analyst

One tag is for one test. There is no tag for a full group of tests, so nobody adds a test to a
promise without a look at it.
