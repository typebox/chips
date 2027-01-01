---
lens-of: RQ-python-string-can-hold-code
---
## Lens: why

A quote that chips reads wrong turns the rest of the file around: text becomes code, and code
becomes text. Then a test gets lost, or a test that nobody runs counts.

## Lens: engineer

From version 3.12 on, Python lets you write `f"{doors["front"]}"`. Here the second `"` does not end
the string. Older versions refuse this, and for all that they take, the rules give the same answer.

In C#, a format has no holes. In Python it has, as in `f"{name:{width}}"`. So a hole can be in a
format, and a format in that hole, thousands deep in a strange file. Keep a list of what is open,
and do not let a function call itself for each hole.

In `f"\N{BULLET}"`, the `{BULLET}` is the name of a character, and chips reads it as a hole. This
makes no difference, because such a name has only letters, digits, spaces and `-`.

Python has strings with a `t` only from version 3.14 on. Python also refuses the quote of a short
string in its own format, as in `f"{t:"}"`. chips lets it pass.

## Lens: business analyst

You do not see any of this. You only see which tests have the tag of a requirement. The list does
not say if a test runs.
