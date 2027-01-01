# Day 16: .NET tests

Now visitors can open the new door with a phone. The program for this runs on a computer in the
office. It is in C#, the main language of .NET.

Eve wrote its tests. She does not like to write `RQ-one-door` again and again, because one wrong
letter is enough. So she gave each id a name, and her editor completes it.

**Your task**

This is a test of Eve, in the file `tests/PhoneTests.cs`:

```csharp
public class PhoneTests
{
    [Fact, Requirement(Rq.OneDoor)]
    public void The_door_opens_from_inside()
    {
        Assert.True(Phone.Opens(Side.Inside));
    }
}
```

And this is the file `tests/Rq.cs`:

```csharp
public static class Rq
{
    public const string OneDoor = "RQ-one-door";
}
```

`Fact` and `Requirement(Rq.OneDoor)` are **attributes**, as on day 15. `Fact` says: this method is a
test. `Requirement(…)` is the **tag**. A `const` is a **constant**: a name for a text that never
changes. So this tag means the same as `Requirement("RQ-one-door")`.

chips does not run a test. It only reads which test has which tag.

- `chips dotnet-tests <folder>` makes the list of day 9 for `<folder>`. Then it reads each file with
  a name that ends with `.cs` below the folders `src`, `test` and `tests` of `<folder>`. For each
  requirement and each test with its tag, it prints one line. This line has the id, two spaces, the
  path, `:` and the number of the line with the name of the test. It ends with 0:

  ```text
  RQ-back-door
  RQ-one-door  tests/PhoneTests.cs:4
  ```

- **A requirement with no test** has a line with only its id.
- The lines are in the order of the bytes of the ids, then of the paths, and then of the line
  numbers. A line never comes two times.
- **When something is wrong, there is no list.** chips ends with 3 and standard output stays empty.
  For each wrong file, standard error has one message, as on day 15. It starts with
  `<path>:<number>:` and a space, or with `<path>:` and a space when there is no line to name. The
  number is that of the first wrong line.
- When `chips find` has no list, `chips dotnet-tests` gives the messages of `chips find` and ends
  with 3.
- It is not an error when `src`, `test` or `tests` is not there. For links, unclear names and names
  that start with a dot, the rules are those of day 9.
- With no name, or with more than one, chips ends with 2 and standard error shows
  `chips dotnet-tests <folder>`. `chips dotnet-tests --help` shows the same on standard output and
  ends with 0.

**What is code?**

Read the file from left to right, as on day 15. When one of these parts starts, go to its end:

| It starts with | It ends |
|---|---|
| `//` | at the end of the line |
| `/*` | at the next `*/`. In C#, such a comment has no others in it. |
| `#`, first on its line | at the end of the line, as in `#region Bob's door` |
| `'` | at the next `'`, but a `\` and the character after it are a pair and do not end it |
| `"` | at the next `"`, but a `\` and the character after it are a pair and do not end it |
| `@"` | at the next `"`, but `""` does not end it, and a `\` means nothing |
| `"""`, or more `"` | at the next group of at least as many `"` |

Now the difficult part. A string with `$` before it can have code in it, between `{` and `}`:

```csharp
var text = $"The {doors["front"]} door opens at {time:HH'h'mm}.";
```

The string starts at `$"` and ends at the last `"`. The code `doors["front"]` has a string of its
own. And after the `:` comes a format, which is text again, so its `'` starts nothing. [A .NET
String Can Hold
Code](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-string-can-hold-code.md) has the
exact rules, and [A .NET Tag Is
Code](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-tag-is-code.md) has those for the
other parts.

When a part does not end, chips refuses the file on the line where the part starts. When it is in a
hole, this is the line where the outer string starts.

**What is a tag?**

- A **word** is a name such as `Fact`, or a word of the language such as `class`. The name of an
  attribute is one or more words, as in `Xunit.Fact`.
- Attributes are in a **section** such as `[Fact, Requirement("RQ-one-door")]`. A test can have more
  than one section. A `[` can also start a list, as in `x = [1, 2]`. [A .NET Tag Has One
  Form](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-tag-has-one-form.md) says when it
  starts a section.
- An attribute is a tag when the last word of its name is `Requirement` or `RequirementAttribute`.
  Then it has exactly this form: `(`, an id and `)`. The id is a string with only `"` around it and
  no `\` in it, or the name of a constant.
- An attribute can say that the method is a test. Then the last word of its name ends with `Fact`,
  `Theory`, `Test` or one of some others. So `[WindowsFact]` does that too. [A .NET Tag Is on a
  Test](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-tag-is-on-a-test.md) has the full
  list, and says what a method is.
- For a constant such as `Rq.OneDoor`, look only at `OneDoor`. Find each
  `const string OneDoor = "…"` in all files that you read. All of them must have the same string. [A
  .NET Constant Holds an
  Id](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-constant-holds-an-id.md) has the
  details.

**What chips refuses**

- A tag with another form, or with a string that is no id in the list
- A tag with a constant that chips does not find, or that has two different strings
- A tag that is not on a test, such as one on a class. For these three, the wrong line is the one
  where the name of the tag starts.
- A section with no end
- A comment, a character or a string with no end. chips names this mistake also when there is
  another one before it in the file.
- A file that is not in UTF-8 or has more than 1 MiB. A U+FEFF at the start is fine.

**What must not be slow**

A file can have 1 MiB of only `$`, `[` or `{`. Somebody can also write holes in holes, thousands
deep. chips must still give its answer in a moment. So do not read the same text again and again.

**Is there an easy way to be wrong?**

Take your reader of day 15 and change the words. Then look at this file:

```csharp
class Doors
{
    #region Bob's door
    string Name(int n) => $"{(n == 1 ? "front" : "back")} /* door";
    #endregion

    [Fact, Requirement(Rq.OneDoor)]
    public void Opens() { }
}
```

In how many places does your reader of day 15 lose its way? And where does it look for `OneDoor`,
when it reads one file at a time?

**If you write in Rust**

This is a plugin in a crate of its own, `chips-dotnet-tests`. The walk, the messages and the list
are the same as on days 11 and 15. Do not copy them. But now each file needs the constants of all
files. So the shared code must read all files one time before it asks for the first tag. Change it
so that days 11 and 15 stay simple.

Read the C# code yourself, and add no parser for it.

**Check it with a tool that knows nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash:

```sh
mkdir -p docs/requirements tests
cp door.md docs/requirements/RQ-one-door.md
printf 'class Rq { public const string OneDoor = "RQ-one-door"; }\n' > tests/Rq.cs
printf 'public class T\n{\n    [Fact, Requirement(Rq.OneDoor)]\n    public void Opens() { }\n}\n' > tests/T.cs
chips dotnet-tests .
sed -n 4p tests/T.cs
```

The last command prints the line that chips names. Do you have tests in C#? Then put this class in
them, and your tags compile:

```csharp
[System.AttributeUsage(System.AttributeTargets.Method, AllowMultiple = true)]
public sealed class RequirementAttribute(string id) : System.Attribute
{
    public string Id => id;
}
```

`dotnet test --list-tests` shows the names of the tests. When each test has a tag, chips must have a
line for each method in that list with its file below `src`, `test` or `tests`. One `Theory` can
have many names there, and one line in chips.

The cases for links and unclear names run only on Linux. Some things have no case: a folder that
chips cannot read, and the reason in a message. So check them yourself.

## New today: one name for one id

An id is in many places: in the requirement, in the code and in the receipts. On day 15, each test
had the id in full. With a constant, all tests share one line. When that line is wrong, chips
refuses each file that has a tag with this constant.

But a name in the code is not an id. The requirement has the id, and the constant only points to it.
So chips shows the id in its list, and never the name `OneDoor`. A person who reads the list does
not need the code.

**The word that grows today:** [tag](../../docs/dictionary/tag.md)

**The ideas behind it:** [state machine](../../docs/concepts/state-machine.md), [table of
names](../../docs/concepts/table-of-names.md)

**Requirements of this day**

- [.NET Tests Are in Three
  Places](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-tests-are-in-three-places.md)
- [.NET Tests Lists Each
  Requirement](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-tests-lists-each-requirement.md)
- [.NET Tests Names Each Wrong
  File](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-tests-names-each-wrong-file.md)
- [.NET Tests Takes One
  Folder](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-tests-takes-one-folder.md)
- [A .NET Constant Holds an
  Id](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-constant-holds-an-id.md)
- [A .NET String Can Hold
  Code](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-string-can-hold-code.md)
- [A .NET Tag Has One
  Form](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-tag-has-one-form.md)
- [A .NET Tag Is Code](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-tag-is-code.md)
- [A .NET Tag Is on a
  Test](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-tag-is-on-a-test.md)
- [A .NET Tag Names a
  Requirement](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-tag-names-a-requirement.md)
- [The .NET Compiler Reads the Same
  Tags](../../docs/epics/find-dotnet-tests/requirements/RQ-dotnet-compiler-reads-the-same-tags.md)

**Decisions of this day**

- [The .NET Attribute Has No
  Package](../../docs/epics/find-dotnet-tests/decisions/DD-dotnet-attribute-has-no-package.md)
