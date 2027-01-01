# Day 17: Python tests

When there is a fire, somebody must know who is still in the house. A small program in Python makes
this list. It asks each door who came in and who went out.

Eve wrote its tests. Many of them are for the front door, all in one class. She does not want to
write the same tag again and again, so she wrote it one time, above the class.

**Your task**

This is the file `tests/test_doors.py`, with only two of the tests:

```python
import pytest


@pytest.mark.requirement("RQ-one-door")
class TestFrontDoor:
    def test_opens_from_inside(self):
        assert opens("front", "inside")

    @pytest.mark.requirement("RQ-back-door")
    def test_closes_with_the_back_door(self):
        assert closes_together("front", "back")
```

A line such as `@pytest.mark.slow` is a **decorator**. It says something about the function or the
class after it. **pytest** is the tool that most teams use to run tests in Python. A decorator that
starts with `@pytest.mark.` is a **marker** of pytest. `@pytest.mark.requirement("RQ-one-door")` is
the **tag**.

chips does not run a test. It only reads which test has which tag.

- `chips python-tests <folder>` makes the list of day 9 for `<folder>`. Then it reads each file with
  a name that ends with `.py` below the folders `src`, `test` and `tests` of `<folder>`. For each
  requirement and each test with its tag, it prints one line. This line has the id, two spaces, the
  path, `:` and the number of the line with `def`. For `async def`, it is the line with `async`. It
  ends with 0:

  ```text
  RQ-back-door  tests/test_doors.py:10
  RQ-one-door  tests/test_doors.py:6
  RQ-one-door  tests/test_doors.py:10
  ```

- **A requirement with no test** has a line with only its id.
- The lines are in the order of the bytes of the ids, then of the paths, and then of the line
  numbers. A line never comes two times.
- **When something is wrong, there is no list.** chips ends with 3 and standard output stays empty.
  For each wrong file, standard error has one message, as on day 15. It starts with
  `<path>:<number>:` and a space, or with `<path>:` and a space when there is no line to name. The
  number is that of the first wrong line.
- When `chips find` has no list, `chips python-tests` gives the messages of `chips find` and ends
  with 3.
- It is not an error when `src`, `test` or `tests` is not there. For links, unclear names and names
  that start with a dot, the rules are those of day 9.
- With no folder, or with more than one, chips ends with 2 and standard error shows
  `chips python-tests <folder>`. `chips python-tests --help` shows the same on standard output and
  ends with 0.

**What is code?**

Read the file from left to right, as on days 15 and 16. When one of these parts starts, go to its
end:

| It starts with | It ends |
|---|---|
| `#` | at the end of the line |
| `"` or `'` | at the next one of the same kind, on the same line or after a `\` at its end |
| `"""` or `'''` | at the next three of the same kind, perhaps many lines later |

In each string, a `\` and the character after it are a pair, and do not end it. And a string with an
`f` before it can have code in it, between `{` and `}`. This part is a **hole**:

```python
text = f"The {doors["front"]} door is open for {seconds:>{width}} seconds."
```

This is almost the same as in C# on day 16. But here the format after the `:` can have code in it
too, as in `{width}`. [A Python String Can Hold
Code](../../docs/epics/find-python-tests/requirements/RQ-python-string-can-hold-code.md) has the
exact rules, also for a `\` before a `{`. [A Python Tag Is
Code](../../docs/epics/find-python-tests/requirements/RQ-python-tag-is-code.md) has those for the
other parts.

**What is in the class?**

In Rust and in C#, `{` and `}` say where a class ends. In Python, the space at the start of a line
says it. This space is the **indentation**.

- A **statement** is the code up to the end of a line. But in `(`, `[` and `{`, it goes on to the
  next line. It also goes on when the line ends with `\`.
- A statement is in the class when it comes after the class and its indentation is larger. The first
  statement that has the same indentation as the class, or a smaller one, is not in it, and nothing
  after it is.
- Empty lines and comments have no indentation that counts.

[A Python Statement Has Its
Space](../../docs/epics/find-python-tests/requirements/RQ-python-statement-has-its-space.md) has the
exact rules, also for tabs.

**What is a tag, and what is a test?**

- A tag is a decorator with `requirement` as the last word of its name. Then it has exactly this
  form: `(`, one string in `"` or `'` with no `\`, perhaps a `,`, and `)`. The string is an id in
  the list.
- A tag belongs to the function or the class after it. Between them can be only other decorators,
  empty lines and comments.
- A function is a test when its name starts with `test`. It can be in classes, but only in test
  classes. It cannot be in another function.
- A class is a **test class** when its name starts with `Test`, or when a word after its name ends
  with `TestCase`. [A Python Tag Is on a
  Test](../../docs/epics/find-python-tests/requirements/RQ-python-tag-is-on-a-test.md) has the exact
  rules.
- A tag on a class is for each test in the class, also for one in a class in the class.

**What chips refuses**

- A tag with another form, or with a string that is no id in the list
- A tag that is not on a test, and not on a class with a test in it. For these two, the wrong line
  is the one with the `@` of the tag.
- The words `mark.requirement` in another place, as in
  `pytestmark = pytest.mark.requirement("RQ-one-door")`. The wrong line is the one with `mark`.
- A string with no end, on the line where it starts. When it is in a hole, this is the line where
  the outer string starts.
- A `(`, `[` or `{` with no end, on its line
- A file that is not in UTF-8 or has more than 1 MiB. A U+FEFF at the start is fine.

A string with no end comes before all others, and then a bracket with no end. chips names these also
when there is another mistake before them in the file.

**What must not be slow**

A file can have 1 MiB of only `(`, `@` or `f"{`. A class can have 20000 tags with the same id, and
20000 tests. Or each line can have one space more than the line before it. chips must still give its
answer in a moment.

**Is there an easy way to be wrong?**

Take the reader of day 16 and change the words. Then look at this file:

```python
class TestBackDoor(
    Doors,
):
    NOTE = """
It opens only from inside.
"""

# Somebody must test this.
    def test_opens(self):
        def test_nothing():
            pass

@pytest.mark.requirement("RQ-one-door")
def test_front(): pass
```

Is `test_opens` in the class? How many tests are here? And which lines have no space before them,
but end nothing?

**If you write in Rust**

This is a plugin in a crate of its own, `chips-python-tests`. The walk, the messages and the list
are the same as on day 15. Do not copy them. A tag needs nothing from another file here, so the
simple way of day 15 is enough. Read the Python code yourself, and add no parser for it.

**Check it with a tool that knows nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash:

```sh
mkdir -p docs/requirements tests
cp door.md docs/requirements/RQ-one-door.md
printf '@pytest.mark.requirement("RQ-one-door")\nclass TestDoor:\n    def test_opens(self):\n        pass\n' > tests/test_door.py
chips python-tests .
sed -n 3p tests/test_door.py
```

The last command prints the line that chips names. Do you have Python on your computer? Then its own
parser can name the line of each function in this file:

```sh
python -c "import ast; [print(x.lineno, x.name) for x in ast.walk(ast.parse(open('tests/test_door.py').read())) if isinstance(x, ast.FunctionDef)]"
```

Do you use pytest? [The decision about the
marker](../../docs/epics/find-python-tests/lenses/DD-python-tag-is-a-marker.md) shows the line for
your settings. Then `pytest -m requirement --collect-only -q` shows the names of all tests with a
tag, also of those in a class with a tag.

The cases for links and unclear names run only on Linux. Some things have no case: a folder that
chips cannot read, and the reason in a message. So check them yourself.

## New today: one tag for many tests

On days 15 and 16, one tag was for one test. chips refused a tag on a group. Today a tag can be on a
class, because pytest works like this, and people expect it.

This is less work, but it has a price. When somebody adds a test to the class next year, it shows
the requirement too. Did this person read the requirement? chips does not know. So use a tag on a
class only when the class has one subject.

Now the list of a team can come from four commands: for Gherkin, Rust, C# and Python. The form is
always the same, and so is the idea: the person who writes the test says which promise it shows.

**The word that grows today:** [tag](../../docs/dictionary/tag.md)

**The ideas behind it:** [tree of parts](../../docs/concepts/tree-of-parts.md),
[stack](../../docs/concepts/stack.md)

**Requirements of this day**

- [A Python Statement Has Its
  Space](../../docs/epics/find-python-tests/requirements/RQ-python-statement-has-its-space.md)
- [A Python String Can Hold
  Code](../../docs/epics/find-python-tests/requirements/RQ-python-string-can-hold-code.md)
- [A Python Tag Has One
  Form](../../docs/epics/find-python-tests/requirements/RQ-python-tag-has-one-form.md)
- [A Python Tag Is Code](../../docs/epics/find-python-tests/requirements/RQ-python-tag-is-code.md)
- [A Python Tag Is on a
  Test](../../docs/epics/find-python-tests/requirements/RQ-python-tag-is-on-a-test.md)
- [A Python Tag Names a
  Requirement](../../docs/epics/find-python-tests/requirements/RQ-python-tag-names-a-requirement.md)
- [A Python Tag on a Class Is for Each
  Test](../../docs/epics/find-python-tests/requirements/RQ-python-tag-on-a-class-is-for-each-test.md)
- [Python Tests Are in Three
  Places](../../docs/epics/find-python-tests/requirements/RQ-python-tests-are-in-three-places.md)
- [Python Tests Lists Each
  Requirement](../../docs/epics/find-python-tests/requirements/RQ-python-tests-lists-each-requirement.md)
- [Python Tests Names Each Wrong
  File](../../docs/epics/find-python-tests/requirements/RQ-python-tests-names-each-wrong-file.md)
- [Python Tests Takes One
  Folder](../../docs/epics/find-python-tests/requirements/RQ-python-tests-takes-one-folder.md)
- [The Python Parser Reads the Same
  Tags](../../docs/epics/find-python-tests/requirements/RQ-python-parser-reads-the-same-tags.md)

**Decisions of this day**

- [The Python Tag Can Be on a
  Class](../../docs/epics/find-python-tests/decisions/DD-python-tag-can-be-on-a-class.md)
- [The Python Tag Is a
  Marker](../../docs/epics/find-python-tests/decisions/DD-python-tag-is-a-marker.md)
