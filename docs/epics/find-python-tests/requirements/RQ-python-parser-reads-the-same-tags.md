---
id: RQ-python-parser-reads-the-same-tags
title: The Python Parser Reads the Same Tags
---
Python has its own parser in the module `ast`. When it finds no mistake in a file and chips does not
refuse the file, both see the same tags. The tags are on the same tests, on the same lines. This
does not count for:

- a file with a `\r` that has no `\n` after it
- a tag in a string with code in it
- a name with letters that Python changes, such as a wide `ｔ`

**Check:** By hand. The judge compares them on random files, and on the library that comes with
Python.
