---
id: RQ-dotnet-tag-is-on-a-test
title: A .NET Tag Is on a Test
---
A tag belongs to the method after its section. Between them can be only other sections. The code
after the last section is a method when both of these are true:

- The first of `(`, `;`, `{`, `}` and `=` in it is a `(`, and at least one word is before this `(`.
- None of the words before this `(` is `class`, `struct`, `record` or `delegate`.

The last word before this `(` gives the number of the line in the list. In most tests this is the
name of the test, or a word on the same line.

The method is a test when one of its attributes has a name whose last word ends with `Fact`,
`Theory`, `Test`, `TestCase`, `TestCaseSource` or `TestMethod`. When the word ends with `Attribute`,
chips first takes that part away. The attributes of a method can be in any order, in one section or
in more.

A section with a word and a `:` at its start counts only when the word is `method`. In each other
one, such as `[return: NotNull]`, no attribute makes the method a test, and a tag there is wrong.

chips refuses a tag that is not on a test, on the line where the name of the tag starts. So a tag on
a class, on a property or on a method that is no test is wrong.
