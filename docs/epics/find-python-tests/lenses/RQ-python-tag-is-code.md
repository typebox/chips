---
lens-of: RQ-python-tag-is-code
---
## Lens: why

A person who takes a test out of use often puts it in a comment or in a long string. Then its tag
must not count, because nobody runs that test.

## Lens: engineer

In a raw string, the `\` stays in the text, but the quote after it still does not end the string. So
you do not need to know if a string is raw here.

Python reads some letters of other languages as the same letter, such as a wide `ｔ` and `t`. chips
compares the bytes, so for chips they are two letters.

## Lens: business analyst

A test in a comment is like a page that somebody crossed out. You can still read it, but it promises
nothing.
