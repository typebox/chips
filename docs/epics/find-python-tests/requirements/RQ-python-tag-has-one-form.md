---
id: RQ-python-tag-has-one-form
title: A Python Tag Has One Form
---
A statement that starts with `@` is a **decorator**. After the `@` comes its name: one or more words
with `.` between them. A tag is a decorator with `requirement` as the last word of its name, as in
`@pytest.mark.requirement("RQ-one-door")`. `@mark.requirement("RQ-one-door")` is a tag too.

After the name come `(`, a string and `)`, and nothing more. One `,` can be after the string. The
string is a short one, with `"` or with `'`. It has no `\` in it and no letter directly before it.
chips refuses a tag with another form, such as one with no string or with two. The wrong line is the
one with its `@`.

A decorator with another name is no tag, and it is no mistake.

chips refuses the words `mark.requirement` in each other place in the code, as in
`pytestmark = pytest.mark.requirement("RQ-one-door")`. This is the word `mark`, a `.` and the word
`requirement`. The wrong line is the one with the word `mark`. It can also be in a decorator with
another name.
