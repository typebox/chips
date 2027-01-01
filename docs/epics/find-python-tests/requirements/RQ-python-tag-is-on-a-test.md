---
id: RQ-python-tag-is-on-a-test
title: A Python Tag Is on a Test
---
A tag belongs to the next statement that is no decorator, whatever its indentation. This must be a
function or a class:

- A function is a statement that starts with `def`, or with `async` and `def`. Its name is the word
  directly after `def`. With no word there, it has no name.
- A class is a statement that starts with `class`. Its name is the word directly after it.

A class is a **test class** when its name starts with `Test`. It is one too when a word in its
statement after the name ends with `TestCase`, as in `class Doors(unittest.TestCase):`. Code after
the `:` on the same line counts too.

A function is a test when its name starts with `test` and it is in no other function. Each class
that it is in must be a test class. It can also be in statements such as `if` and `with`.

chips refuses a tag on a function that is no test. It also refuses a tag with no function and no
class after it. The wrong line is the one with the `@` of the tag.
