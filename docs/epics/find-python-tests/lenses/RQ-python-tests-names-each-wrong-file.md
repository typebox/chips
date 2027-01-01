---
lens-of: RQ-python-tests-names-each-wrong-file
---
## Lens: why

A file that chips skips can hold the only test of a requirement. So it is better to have no list
than a list with a hole.

## Lens: engineer

A Python file can say that it has another encoding, with a line such as `# coding: latin-1`. chips
does not read this line. An editor can save the file again in UTF-8.

Some projects keep files with mistakes below `tests`, for the tests of a tool. Give such a file
another name, such as `broken.py.txt`, or put it in a folder with a dot first.

## Lens: business analyst

You see all wrong files after one run, and you can give each one to the person who wrote it.
