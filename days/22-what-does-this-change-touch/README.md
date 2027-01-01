# Day 22: what does this change touch?

Mia wants to close the door at night. She changes one line of `src/door.rs`, and asks Ben to look at
it. Ben asks: "Which promises does this touch?"

The tests of all promises need an hour. Nobody waits an hour to answer a question. But chips knows
since yesterday which lines each test runs.

**Your task**

`chips touched <folder> <traces> <diff>` says what the change touches, and runs no test. `<traces>`
is a folder with the traces of day 21. Each one has the name `<id>.txt`. `<diff>` is a file that
`git diff` wrote. This is the one of Mia:

```diff
diff --git a/src/door.rs b/src/door.rs
index 6229a6d..7fe05ac 100644
--- a/src/door.rs
+++ b/src/door.rs
@@ -2,7 +2,7 @@
 
 /// Opens the door for a guest who has the key.
 pub fn open(key: &str) -> bool {
-    if key::is_good(key) {
+    if key::is_good(key) && !night() {
         return true;
     }
     false
```

And this is the answer:

```text
RQ-back-door  missing
RQ-one-door  code
```

The tests of `RQ-one-door` ran line 5, which changes. Nobody knows if those of `RQ-back-door` ran it
too, because there is no trace.

`<folder>` is the repository **before** the change. The traces have the line numbers of that time.

**The answer**

There is one line for each requirement, in the order of `chips find`: the id, two spaces and the
words, with one space between them. chips ends with 0. These are the words, in their order:

- `document`: the diff has the document of this requirement.
- `test`: the diff has a file with a test that has its tag. The line does not matter.
- `missing`: there is no trace.
- `old`: `chips check-trace` says no about the trace.
- `code`: the trace is current, and the change touches a line of it.
- `file`: the trace is current, and the diff has a file of it. But the change touches no line of it.
- `untouched`: there is no other word.

Of `missing`, `old`, `code` and `file`, there is never more than one.

**Which lines does a change touch?**

Only old lines have a number in the trace. In a hunk, the lines with `-` and `+` that follow each
other are one block.

- A block with a `-` touches each line with `-`, and nothing more.
- A block with only `+` touches the old line before it and the old line after it. At the start or
  the end of the file, there is only one.
- Lines with a space at the start touch nothing. They are there to find the place.

So a moved line counts in both places. A new file touches no line. In the diff of a removed file,
each line has a `-`.

**The form of a diff**

chips reads the full diff first. At the first wrong line it ends with 3, with one line on standard
error that starts with `<diff>:<number>: `. When the diff ends too early, this is the number after
its last line.

- One `\r` at the end of a line is not a part of it. The three bytes `EF BB BF` at the start of the
  diff do not count.
- Outside of a hunk, each line that starts with `--- ` is the start of a file. It is `--- a/<path>`.
  The next line is `+++ b/<path>`, with the same path. After a path, a tab and more text can follow.
  A path has the same form as in a trace.
- For a new file, the first path is `/dev/null`. For a removed file, the second one is. Each file is
  in the diff one time. When it is there again, its first line with a path is wrong.
- One or more hunks follow. A hunk starts with `@@ -<first>,<count> +<first>,<count> @@`. After it,
  a space and more text can follow. Without `,<count>`, the count is 1. Each number is `0`, or it
  has no 0 at the start and at most 18 digits.
- The first numbers are for the old lines, and the others for the new lines. Hunks are in the order
  of the old lines, and no two have the same old line. With the count 0, `<first>` is the line
  before the new lines. So `-5,0` can follow `-5`, but not the other way, and two hunks with `-5,0`
  are fine.
- When the count of the old lines is not 0, the first old line is not 0. The first number for the
  new lines has no meaning for chips.
- Not both counts are 0. The old side of a new file is `-0,0`. The new side of a removed file has
  the count 0.
- Then the lines of the hunk follow, until both counts are full. The first character is a space for
  a line on both sides, `-` for an old line, and `+` for a new one. An empty line is the same as one
  space. A line that starts with `\` has no meaning, but it cannot be the first one. After the last
  line of a hunk, it is still a part of the hunk.
- Lines before a file are text, and chips does not look at them. But outside of a hunk, a line must
  not start with `rename from `, `copy from `, `Binary files `, `GIT binary patch`, `diff --cc `,
  `diff --combined `, `* Unmerged path `, `Submodule `, `+++ ` or `@@`. chips cannot read these
  changes, and it must not be silent about them.
- The line after a hunk must not start with a space, a `+` or a `-`. Only two lines are fine there:
  the `--- ` of the next file, and the line `-- ` at the end of a patch.
- A change with no changed line, such as a new mode or an empty file, has no line `--- `. So it is
  not in the answer.

When no line changes in the diff, there is one line that starts with `<diff>: `. It is the same when
chips cannot read `<diff>`, and when it has more than 64 MiB.

**The diff and the folder**

After the form, chips compares the diff with the files, in the order of the diff. At the first
difference it ends with 3, with one line that starts with `<diff>:<number>: `.

- The file is not there, or it is no regular file, or chips cannot read it: the number of the line
  with the path. As on day 21, a link is no file, and the capitals must be right.
- Something has the name of the new file, or a part of its path is no folder: the number of the line
  with `+++`. It is the same when the diff removes what is there. A name with other capitals is
  another name, on each system.
- An old line is not the same as in the file, or is after its end: the number of that line in the
  diff. One `\r` at the end does not count, on both sides.
- A hunk with no old line starts after the end of the file: the number of the line with `@@`.
- A removed file has a line that is not in the diff: the number of the line with its path. chips
  looks at this after the old lines of that file.

**The traces**

- `<traces>` itself can be a link to a folder. chips does not look at a name in it that starts with
  a dot.
- Each other name must be `<id>.txt`, and a regular file. Its text must have the form of a trace,
  for the same id.
- For each name that breaks this, there is one line, in the order of the bytes of the names. It
  starts with `<traces>/<name>: `, or with `<traces>/<name>:<number>: ` for a wrong line in the
  trace. Only when the form is right and the id is another one, that is line 2.
- Names that are not UTF-8 or that have a control character get one line together. It starts with
  `<traces>: `, and it comes first. This is also the line when chips cannot list the folder.
- A trace for an id that is not in the list must have the right form too. After that, it means
  nothing.

`<traces>` and `<diff>` are in a message as they are on the command line.

**What comes first**

chips goes through these steps, and stops with 3 at the first one that has something to say:

1. `chips find` has no list: its messages.
2. A file with tests is unclear: the lines of `chips approval`.
3. The folder of the traces has something wrong.
4. The diff has a wrong form.
5. The diff and the folder are not the same.
6. chips cannot read a file that a trace names: one line for each such file, which starts with
   `<path>: `. They are in the order of the bytes of the paths. A trace for an id that is not in the
   list does not count here.

chips writes no file. With another number of words, it ends with 2 and standard error shows the
usage. `--help` as the only word shows the usage too, and ends with 0.

**If you write in Rust**

This day is a crate of its own, `chips-touched`. It shares most of its work:

- `chips-trace` knows the form of a trace, when it is current, and which file a path names. Make
  public what you need, and do not copy it. Somebody must read a full folder of traces now, and
  later days need that too.
- `chips-approvals` has the fingerprint of the tests, and the plugins that find tests give the file
  of each one.

Read the diff as bytes. A line of a file need not be UTF-8, but a path must be.

**Is there an easy way to be wrong?**

Remove a line of SQL that starts with `-- a/`. In the diff, it starts with `--- a/`. Does your
program think that a new file starts there?

Make a diff with `git diff -U0` and one with `git diff -U10`. Is the answer the same?

**Check it with a tool that knows nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`.
Start these commands in the folder of the repository. On Windows, use Git Bash:

```sh
cd days/22-what-does-this-change-touch/cases/a-missing-trace/files
chips touched . traces change.diff
patch --dry-run -p1 < change.diff && echo "patch agrees: this diff fits the folder"
cd -
```

Change one old line in `change.diff`, and both tools must refuse it.

Some things have no case, so check them yourself: a file that chips has no permission to read, and
the reason in a message.

## New today: ask the change which tests it needs

**A change is small, and the tests are many.** When you know which lines each test ran, you can
start with the tests that matter. Large companies do this each day, because a full run takes too
long.

**The trace is a memory.** It says what the tests ran one time, in the files of that time. So [the
folder must be the one before the
change](../../docs/epics/touched/requirements/RQ-touched-needs-the-folder-before-the-change.md), and
chips compares each old line to be sure. An old trace has old numbers, and chips does not use them.

**A new line has no past.** No test ran it, because it was not there. So [chips looks at its
neighbours](../../docs/epics/touched/decisions/DD-touched-counts-new-lines-by-their-neighbours.md).
That is a choice, and it is wrong sometimes. The word `untouched` is not a promise: run all tests
before a release.

**New words:** [diff](../../docs/dictionary/diff.md), [hunk](../../docs/dictionary/hunk.md)

**The idea behind it:** [test selection](../../docs/concepts/test-selection.md)

**Requirements of this day**

- [Git Writes the
  Diff](../../docs/epics/touched/requirements/RQ-touched-agrees-with-common-tools.md)
- [The Change Counts the Old
  Lines](../../docs/epics/touched/requirements/RQ-touched-counts-the-lines-that-change.md)
- [Each Requirement Has a Line in the
  Answer](../../docs/epics/touched/requirements/RQ-touched-has-a-line-for-each-requirement.md)
- [The Change Has No Answer for Unclear
  Files](../../docs/epics/touched/requirements/RQ-touched-has-no-answer-for-unclear-files.md)
- [The Change Names What Nobody
  Knows](../../docs/epics/touched/requirements/RQ-touched-names-what-nobody-knows.md)
- [The Change Needs the Folder Before the
  Change](../../docs/epics/touched/requirements/RQ-touched-needs-the-folder-before-the-change.md)
- [The Change Reads a Folder of
  Traces](../../docs/epics/touched/requirements/RQ-touched-reads-a-folder-of-traces.md)
- [The Change Refuses an Unclear
  Diff](../../docs/epics/touched/requirements/RQ-touched-refuses-an-unclear-diff.md)
- [The Change Takes a Folder, the Traces and a
  Diff](../../docs/epics/touched/requirements/RQ-touched-takes-three-words.md)

**Decisions of this day**

- [New Lines Count by Their
  Neighbours](../../docs/epics/touched/decisions/DD-touched-counts-new-lines-by-their-neighbours.md)
- [The Change Never Runs a Test](../../docs/epics/touched/decisions/DD-touched-never-runs-a-test.md)
