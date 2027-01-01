# Day 15: Rust tests

The new door has a lock with a small computer in it. Its program is in Rust, and so are its tests.

The fire inspector is back, with the same question. "Which test shows that the door opens from
inside?" Ana looks in the list of day 11. It says that nobody tests this. But Eve wrote a test last
week. It is in the code of the lock, where chips does not look.

**Your task**

This is the test of Eve, in the file `src/lock.rs`:

```rust
#[cfg(test)]
mod tests {
    use chips_tag::requirement;

    #[test]
    #[requirement("RQ-one-door")]
    fn opens_from_inside() {
        assert!(super::opens(super::Side::Inside));
    }
}
```

A line such as `#[test]` is an **attribute**. It says something about the function after it.
`#[test]` says: this function is a test. `#[requirement("RQ-one-door")]` is the **tag**. It says:
this test shows the requirement RQ-one-door.

chips does not run a test. It only reads which test has which tag.

- `chips rust-tests <folder>` makes the list of day 9 for `<folder>`. Then it reads each file with a
  name that ends with `.rs` below the folders `src`, `tests` and `crates` of `<folder>`. For each
  requirement and each test with its tag, it prints one line. This line has the id, two spaces, the
  path, `:` and the number of the line with `fn`. It ends with 0:

  ```text
  RQ-back-door
  RQ-one-door  src/lock.rs:7
  ```

- **A requirement with no test** has a line with only its id.
- The lines are in the order of the bytes of the ids, then of the paths, and then of the line
  numbers. A line never comes two times.
- A test can have more than one tag. The attributes of a test can be in any order.
- **When something is wrong, there is no list.** chips ends with 3 and standard output stays empty.
  For each wrong file, standard error has one message, as on day 11. It starts with
  `<path>:<number>:` and a space, or with `<path>:` and a space when there is no line to name. The
  number is that of the first wrong line.
- When `chips find` has no list, `chips rust-tests` gives the messages of `chips find` and ends with
  3.
- It is not an error when `src`, `tests` or `crates` is not there. For links, unclear names and
  names that start with a dot, the rules are those of day 9.
- With no name, or with more than one, chips ends with 2 and standard error shows
  `chips rust-tests <folder>`. `chips rust-tests --help` shows the same on standard output and ends
  with 0.

**What is code?**

A tag counts only where Rust reads code. Read the file from left to right. When one of these parts
starts, go to its end, and look for nothing in it:

| It starts with | It ends |
|---|---|
| `//` | at the end of the line |
| `/*` | at its `*/`. Such a comment can have others in it. |
| `"` | at the next `"`, but `\"` does not end it |
| `r"`, `r#"`, `r##"` and so on, also with `br` or `cr` | at the next `"` with as many `#` after it |
| `'` | It is a character, such as `'x'`, `'"'` or `'\''`. But in `'static` it is only the start of a name. |

[A Rust Tag Is Code](../../docs/epics/find-rust-tests/requirements/RQ-rust-tag-is-code.md) has the
exact rule for each part. When a part does not end, chips refuses the file on the line where the
part starts.

**What is a tag?**

- An attribute is `#[`, its name, perhaps more, and `]`. The name is one or more words with `::`
  between them, such as `tokio::test`. Whitespace and comments can be between all parts.
- It is a tag when the last word of its name is `requirement`. Then it has exactly this form: `(`,
  one string that starts with `"` and has no `\`, and `)`. The string is an id in the list.
- It says that the function is a test when the last word of its name ends with `test`. So
  `#[tokio::test]` and `#[rstest]` do that too.
- The tag, the other attributes and the function come directly after each other. Before `fn`, there
  can be words such as `pub` and `async`. [A Rust Tag Is on a
  Test](../../docs/epics/find-rust-tests/requirements/RQ-rust-tag-is-on-a-test.md) has the full
  list.

**What chips refuses**

- A tag with another form, or with a string that is no id in the list
- A tag with no test after it. The wrong line is the one with the `#` of the tag.
- An attribute with no end, and `#![requirement("RQ-one-door")]` with a `!`
- A comment, a string or a character with no end. chips names this mistake also when there is
  another one before it in the file.
- A file that is not in UTF-8 or has more than 1 MiB. A U+FEFF at the start is fine.

**Is there an easy way to be wrong?**

Search each line for `#[requirement("`, and take the next line with `fn`. This is two lines of code,
and it is right for the test of Eve. But look at this file:

```rust
/* Not today:
#[test]
#[requirement("RQ-back-door")]
fn the_back_door_opens() {}
*/
const QUOTE: char = '"';
```

What does your program say about the back door? And what does it think after the last line, when it
does not know that `'"'` is a character?

**If you write in Rust**

This is a plugin in a crate of its own, `chips-rust-tests`. Look at the crate of day 11: the walk,
the messages and the list are almost the same. Do not copy them. [The
architecture](../../docs/architecture.md#the-crates) says where code goes that two crates need. Read
the Rust code yourself, and add no parser for it.

Rust refuses an attribute that it does not know. So this day has a second crate, `chips-tag`, with
the attribute `requirement`. It is a crate of the kind `proc-macro`, and it gives each function back
as it was. [A Rust Tag Changes
Nothing](../../docs/epics/find-rust-tests/requirements/RQ-rust-tag-changes-nothing.md) says what it
must do.

When you write in another language, you do not need the second crate.

**Check it with a tool that knows nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash:

```sh
mkdir -p docs/requirements src
cp door.md docs/requirements/RQ-one-door.md
printf '#[test]\n#[requirement("RQ-one-door")]\nfn opens() {}\n' > src/lib.rs
chips rust-tests .
sed -n 3p src/lib.rs
```

The last command prints the line that chips names. Do you have a package with tests in Rust? Then
`cargo test -- --list` shows their names. When each test has a tag, chips must have a line for each
name, with the `fn` of that test. The names of examples in comments do not count. chips can have
more lines, such as one for a test that runs only on another system.

The cases for links and unclear names run only on Linux. Some things have no case: a folder that
chips cannot read, the crate `chips-tag`, and the reason in a message. So check them yourself.

## New today: the same idea in another language

On day 11, the tag was a word in a text that each person can read. Today it is a line of code. The
language is new, but the idea is the same: the person who writes the test says which promise it
shows.

Look at the two lists together. `chips tests` can say that a requirement has no scenario, and
`chips rust-tests` that it has a test. When all lists show only its id, chips found no test with its
tag. A test with no tag can still be there.

A test in Rust and a scenario are not the same for your team. The business analyst can read a
scenario and say: "This is not what I asked for." Nobody asks them to read Rust. So a promise to a
customer needs a scenario, and a detail of the lock can have a test in Rust.

**The word that grows today:** [tag](../../docs/dictionary/tag.md)

**The idea behind it:** [state machine](../../docs/concepts/state-machine.md)

**Requirements of this day**

- [A Rust Parser Reads the Same
  Tags](../../docs/epics/find-rust-tests/requirements/RQ-rust-parser-reads-the-same-tags.md)
- [A Rust Tag Changes
  Nothing](../../docs/epics/find-rust-tests/requirements/RQ-rust-tag-changes-nothing.md)
- [A Rust Tag Has One
  Form](../../docs/epics/find-rust-tests/requirements/RQ-rust-tag-has-one-form.md)
- [A Rust Tag Is Code](../../docs/epics/find-rust-tests/requirements/RQ-rust-tag-is-code.md)
- [A Rust Tag Is on a
  Test](../../docs/epics/find-rust-tests/requirements/RQ-rust-tag-is-on-a-test.md)
- [A Rust Tag Names a
  Requirement](../../docs/epics/find-rust-tests/requirements/RQ-rust-tag-names-a-requirement.md)
- [Rust Tests Are in Three
  Places](../../docs/epics/find-rust-tests/requirements/RQ-rust-tests-are-in-three-places.md)
- [Rust Tests Lists Each
  Requirement](../../docs/epics/find-rust-tests/requirements/RQ-rust-tests-lists-each-requirement.md)
- [Rust Tests Names Each Wrong
  File](../../docs/epics/find-rust-tests/requirements/RQ-rust-tests-names-each-wrong-file.md)
- [Rust Tests Takes One
  Folder](../../docs/epics/find-rust-tests/requirements/RQ-rust-tests-takes-one-folder.md)

**Decisions of this day**

- [Each Language Has Its Own
  Command](../../docs/epics/find-rust-tests/decisions/DD-each-language-has-its-own-command.md)
- [The Rust Tag Is an
  Attribute](../../docs/epics/find-rust-tests/decisions/DD-rust-tag-is-an-attribute.md)
