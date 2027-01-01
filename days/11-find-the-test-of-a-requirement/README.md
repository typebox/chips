# Day 11: find the test of a requirement

chips now finds your 200 requirements, and the lock keeps their receipts. On Monday, the fire
inspector points to one line: "The door of the fire exit opens from inside." They ask: "Which test
shows this?"

Ana knows it, but Ana is on holiday. Ben searches for "fire" and finds a test with the name `door
works`. Is that the one? He asks for one more day.

Today the test itself gives the answer. The person who writes the test puts a **tag** on it, and
chips reads the tags.

**Your task**

A test looks like this. It is the file `features/house.feature`:

```gherkin
Feature: The doors of the house

  @RQ-one-door
  Scenario: A person comes in
    Given a closed door
    When the person opens it
    Then the person is in the house
```

The word `@RQ-one-door` is the tag. It is `@` and the id of a requirement, and it says: this test
shows the requirement RQ-one-door.

This language is **Gherkin**, and tools such as Cucumber run it. These are its parts:

- A **scenario** is one test, and its lines such as `Given` and `When` are its **steps**.
- A file has one **feature**. A **rule** can put some of its scenarios together.
- A scenario can have a table below the line `Examples:`. Then the test runs one time for each row.

chips does not run a test. It only reads which scenario has which tag.

- `chips tests <folder>` makes the list of day 9 for `<folder>`. Then it reads each file below the
  folder `features` of `<folder>` with a name that ends with `.feature`. For each requirement and
  each scenario with its tag, it prints the id, two spaces, the path, `:` and the line number of
  `Scenario:`. It ends with 0:

  ```text
  RQ-back-door
  RQ-one-door  features/house.feature:4
  ```

- **A requirement with no test** has a line with only its id. Here, no scenario has the tag
  of the back door.
- The lines are in the order of the bytes of the ids, then of the paths, and then of the line
  numbers. Line 9 comes before line 10.
- **A tag before `Feature:`** is for each scenario in the file. **A tag before `Rule:`** is for each
  scenario of that rule, up to the next `Rule:`. The same tag two times gives one line.
- **A tag that names nothing is an error.** A tag that starts with `@RQ-` must be `@` and an id in
  the list. Small letters at the start, as in `@rq-one-door`, are the same error. Each other tag,
  such as `@slow`, means nothing to chips.
- A tag that starts with `@RQ-` before `Examples:` is an error, because it is only for some rows of
  a table.
- **When something is wrong, there is no list.** chips ends with 3 and standard output stays empty.
  For each wrong file, standard error has one message. It starts with `<path>:<number>:` and a
  space. The number is that of the first wrong line in the file. When there is no line to name, the
  start is `<path>:` and a space. chips looks at all files before it stops.
- When `chips find` has no list, `chips tests` gives the messages of `chips find` and ends with 3.
  It says nothing about `features`.
- It is not an error when there is no folder `features`: then there are no tests. A `features` that
  is not a folder is an error. For links, unclear names and names that start with a dot, the rules
  are those of day 9.
- With no name, or with more than one, chips ends with 2 and standard error shows `chips tests
  <folder>`. `chips tests --help` shows the same on standard output and ends with 0.

**How to read a line of Gherkin**

First take away all whitespace at the start of the line: spaces, tabs and each other whitespace of
Unicode. Then the first characters say what the line is:

| The line starts with | It is |
|---|---|
| nothing, or `#` | An empty line, or a comment. It changes nothing. |
| `@` | Tags for the next line that is not empty and not a comment. Tags can be on more than one line. |
| `Feature:`, `Ability:` or `Business Need:` | The feature. There is one in a file. |
| `Rule:` | A part of the feature |
| `Background:` | Steps for all scenarios. It is not a scenario. |
| `Scenario:`, `Example:`, `Scenario Outline:` or `Scenario Template:` | A scenario |
| `Examples:` or `Scenarios:` | A table for the scenario above it |
| `Given `, `When `, `Then `, `And `, `But ` or `* ` | A step, in a background or a scenario. After `Examples:`, such a line is only text. |
| `"""`, or three times `` ` `` | The start of a doc string, only directly after a step. Empty lines and comments can be between them. |
| something else | Text or a row of a table. It means nothing to chips. |

- **A doc string** is a long text in a step. All lines in it are text, up to a line that starts with
  the same three characters.
- **A word at another place is only text.** Before the feature, no text is allowed. `Examples:`
  counts only in a scenario, and `Background:` only before the first scenario of a feature or a
  rule. A second `Feature:` is text.
- **A line with tags** is each line that starts with `@`. In it, a `#` with a space or a tab before
  it starts a comment. A tag starts with `@` and goes up to the next `@`. Spaces and tabs at its end
  are not a part of it, and `@` alone is no tag.

**What chips refuses**

- Tags with no feature, rule, scenario or examples after them. The wrong line is the first line of
  these tags.
- A tag with whitespace in it, such as `@one door`.
- Text before the feature.
- A doc string that does not end. The wrong line is the one that starts it.
- A comment such as `# language: fr` before the feature. chips knows only English, which is `en`.
  [Tests Refuses Unclear
  Gherkin](../../docs/epics/find-tests/requirements/RQ-tests-refuses-unclear-gherkin.md) has the
  exact form.
- A `\r` that is not a part of `\r\n`, and a file that is not UTF-8 or larger than 1 MiB. A U+FEFF
  at the start is fine.

**Is there an easy way to be wrong?**

Search the file for `@RQ-` and for `Scenario:`, and you are nearly done. But look at this step:

```gherkin
    Given a page with this text:
      """
      @RQ-back-door
      Scenario: this is only an example
      """
```

What does your program say about the back door?

**If you write in Rust**

This day is a crate of its own. The walk through the folders is almost that of day 9, so use it
again. [The architecture](../../docs/architecture.md#the-crates) says where code goes that two
crates need. Read the Gherkin yourself, and add no crate for it.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash:

```sh
mkdir -p docs/requirements features
cp door.md docs/requirements/RQ-one-door.md
printf 'Feature: doors\n\n  @RQ-one-door\n  Scenario: in\n    Given a door\n' > features/house.feature
chips tests .
sed -n 4p features/house.feature
```

The last command prints the line that chips names. Do you have Cucumber? When it reads a file and
chips prints a list, both see the same scenarios, on the same lines and with the same tags. They do
not always refuse the same files.

The cases for links and unclear names run only on Linux. Some things have no case: a folder that
chips cannot read, and the reason in a message. So check them yourself.

## New today: the promise and its test

Look at the list with your team, and read the lines with only an id first. Each one is a promise
that no scenario names.

A tag is a claim of a person. chips can say that the test names the promise, but not that the test
is good. And nobody ran the test yet. On day 12, chips reads the report of a test tool.

**New words:** [scenario](../../docs/dictionary/scenario.md), [tag](../../docs/dictionary/tag.md)

**The idea behind it:** [tree of parts](../../docs/concepts/tree-of-parts.md)

**Requirements of this day**

- [Examples Have No Tag of a
  Requirement](../../docs/epics/find-tests/requirements/RQ-examples-have-no-requirement-tag.md)
- [Gherkin Reads the Same
  Tags](../../docs/epics/find-tests/requirements/RQ-gherkin-reads-the-same-tags.md)
- [A Tag Is for Each Scenario Below
  It](../../docs/epics/find-tests/requirements/RQ-tag-is-for-each-scenario-below-it.md)
- [A Tag Names a
  Requirement](../../docs/epics/find-tests/requirements/RQ-tag-names-a-requirement.md)
- [A Tag Needs a Scenario, a Rule or a
  Feature](../../docs/epics/find-tests/requirements/RQ-tag-needs-a-scenario-a-rule-or-a-feature.md)
- [Tests Are Below
  Features](../../docs/epics/find-tests/requirements/RQ-tests-are-below-features.md)
- [Tests Follows No Link](../../docs/epics/find-tests/requirements/RQ-tests-follows-no-link.md)
- [Tests Lists Each
  Requirement](../../docs/epics/find-tests/requirements/RQ-tests-lists-each-requirement.md)
- [Tests Names Each Wrong
  File](../../docs/epics/find-tests/requirements/RQ-tests-names-each-wrong-file.md)
- [Tests Refuses Unclear
  Gherkin](../../docs/epics/find-tests/requirements/RQ-tests-refuses-unclear-gherkin.md)
- [Tests Takes One Folder](../../docs/epics/find-tests/requirements/RQ-tests-takes-one-folder.md)

**Decisions of this day**

- [The Gherkin Is in English](../../docs/epics/find-tests/decisions/DD-gherkin-is-in-english.md)
- [The Tag Is on the Test](../../docs/epics/find-tests/decisions/DD-tag-is-on-the-test.md)
- [Tests Have One Place](../../docs/epics/find-tests/decisions/DD-tests-have-one-place.md)
