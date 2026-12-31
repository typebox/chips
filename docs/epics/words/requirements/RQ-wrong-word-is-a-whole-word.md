---
id: RQ-wrong-word-is-a-whole-word
title: A Wrong Word Is a Whole Word
---
The characters of a word are `A` to `Z`, `a` to `z`, `0` to `9`, and each character from U+00C0 on.
Those from U+2000 to U+206F are not, because they are spaces and marks. A `-` between two characters
of a word is a part of the word too.

chips compares full words. So `digest` is not in `digests`, and not in `pre-digest`. The letters `A`
to `Z` are the same as `a` to `z`. Each other character is only the same as itself.

A wrong word such as `test case` has two words or more. It is in the text when only spaces, tabs and
line ends are between these words. They must be in one paragraph.
