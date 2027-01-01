# Day 21: which lines does a test run?

"The code of the door must change," says Ben. "Which promises can break?"

Nobody knows. There are 40 requirements, and each one has a test. Somebody must read all the tests,
and then all the code that they use. So Ben runs everything, waits an hour, and hopes.

But the computer knows the answer already. While a test runs, a tool can write down each line of the
program that it uses.

**Your task**

That tool writes a **coverage report**: how often did each line run? chips reads the report of one
run, and keeps only what matters for one requirement. The result is a **trace**.

`chips trace <folder> <id> <report>` prints the trace of the requirement `<id>` and ends with 0:

```text
trace: 1
requirement: RQ-one-door
tests-sha256: dd7ae713e336a2354fe089f7852fa7597a3b94212e60aeac7a55217f29dcba93
file: src/door.rs
file-sha256: 6229a6d1be19dcc320b64dbd64e431d5743af52fa2a147729d9b990a2130c68a
lines: 4-6 9
file: src/key.rs
file-sha256: 067c4f8cb99550c19fdbeedebdff8feb69d8d0574263034c007c73c4b3555811
lines: 1-3
```

The tests of this requirement ran lines 4, 5, 6 and 9 of `src/door.rs`. They did not run line 7.

`chips check-trace <folder> <trace>` says if a trace is still good for the files of today. When
nothing changed, it prints the id, two spaces and `current`, and ends with 0:

```text
RQ-one-door  current
```

When something changed, it ends with 1 and names each change on standard error:

```text
tests: they changed after the trace
file: src/key.rs: it changed after the trace
```

Both commands write no file. With another number of words, chips ends with 2 and standard error
shows the usage. `--help` as the only word shows the usage too, and ends with 0. An `<id>` that does
not have the form of an id also ends with 2, with one line that starts with `id: `.

**What is in a coverage report**

The report has the form **LCOV**. It has one record for each file:

```text
SF:src/door.rs
DA:4,1
DA:7,0
end_of_record
```

- `SF:` has the path of a file. `end_of_record` ends its record.
- `DA:` has the number of a line, a comma and a count. The line ran when the count is more than 0.
  Some tools write a second comma and more text. That text means nothing.
- Each other line means nothing to chips, such as `TN:`, `FNDA:` or an empty line. This is also true
  outside a record.
- One file can have two records, and one line can have two `DA`. Then the line ran when one of them
  says so.
- One `\r` at the end of a line means nothing, and so does one U+FEFF at the start of the report.

**The trace**

- `tests-sha256` is the same number as in an approval of day 20.
- There is one file or more. Each file with a line that ran has three lines: `file`, `file-sha256`
  and `lines`. The files are in the order of the bytes of their paths. A file in which no line ran
  is not in the trace.
- `lines` has the numbers from small to large, with one space between them. Lines that follow each
  other are one part, with `-`: `4-6`. Two lines are enough for that: `4-5`.

**Which file is it?**

A tool can write `src/door.rs`, `src\door.rs` or `C:\house\src\door.rs` for one file. In the trace
it is always `src/door.rs`.

1. Read each `\` as `/`.
2. Does the path start with `/`, or with one letter and `:`? Then it is a full path, and it must
   start with the full path of `<folder>` and a `/`. Take both forms of that path: as the system
   gives it, and after each link in it. The letter of a drive can be small or large. Keep the part
   after it. A relative `<folder>` starts at the current folder as the system call gives it, and the
   variable `PWD` does not count.
3. Now it is a path in `<folder>`. No part is empty or ends with a dot or a space, so `..` is wrong
   too. It does not start with one letter and `:`, and there is no control character in it.
4. Each part has the same name on the disk, with the same capitals. No part is a link, and the last
   one is a regular file.
5. chips can read the file, and it has each line that ran. It has one line for each `\n`, and one
   more when there is text after the last `\n`.

chips asks this only for the records with a line that ran. A tool also names files of other people,
and as long as no line of them ran, they do not matter. Did a line of such a file run? Then tell the
tool to leave that file out.

A short path counts from `<folder>`. But some tools count from the folder where they started, or
from the root of the project. chips cannot see that. So look at one `SF` of your own report first. A
wrong one can name another file with the same path.

**When there is no trace**

chips goes through these steps, and stops at the first one that has something to say:

1. `chips find` has no list: its messages, and 3.
2. `<id>` is not in that list: one line that starts with `<id>: `, and 3.
3. A file with tests is unclear: the lines of `chips approval`, and 3.
4. The form of the report is wrong: one line, and 3. The list below says what is wrong.
5. A file is wrong, by the rules 2 to 5 above: one line and 3, in the same form. Take the first
   record with something wrong. The number is that of its `SF`, also when chips cannot read the
   file. Sometimes only a line is not in the file. Then it is that of its first `DA` with such a
   line and a count of more than 0.
6. No test has the tag of the requirement: a line that starts with `test: `. No line ran at all: a
   line that starts with `line: `. Both can be there, in this order. This is a no, so chips ends
   with 1.

The line of step 4 starts with `<report>:<number>: `, with the first wrong line of the report. These
lines are wrong:

- an `SF` in a record that has no end yet, or an `SF` with no path;
- a `DA` or an `end_of_record` that is not in a record;
- a `DA` that is not a line, a comma and a count, both with only digits, or that has the line 0.

Sometimes there is no line to name, and then it starts with `<report>: `. This is so when the last
record has no end, or when there is no record. It is also so for a report that chips cannot read,
that is not UTF-8, or that is larger than 64 MiB.

**When is a trace old?**

`chips check-trace` also stops first when `chips find` has no list, and then when a file with tests
is unclear. Then it reads the trace. Only the exact form above is a trace. Each other text gets one
line that starts with `<trace>:<number>: `, and 3. The number is that of the first wrong line, or
the one that a missing line must have. Examples of a wrong line:

- a file that is there two times, or files in another order;
- a path that breaks rule 3, a full path, or a path with a `\`;
- `4 5` in place of `4-5`, `4-4`, `9 4`, `04`, or a number with more than 18 digits;
- a `\r`, or text after the last line.

With no line to name, it starts with `<trace>: `. This is for a trace that chips cannot read, that
is not UTF-8, or that is larger than 64 MiB.

Then chips compares. Each of these has one line on standard error, in this order, and chips ends
with 1:

- `requirement: ` when the id is not in the list any more. Then chips does not compare the tests.
- `tests: ` when `tests-sha256` is not that of today.
- `file: <path>: ` for each file with another fingerprint, and for each one that is not there. Only
  what rule 4 allows is the file. A folder, a link, a pipe or a name with other capitals is not.

When chips cannot read one of the files, there is no answer. Then it ends with 3, and the only lines
start with `<path>: `. The words after each start are your own.

**If you write in Rust**

This day is a crate of its own, `chips-trace`, with both commands. It needs the fingerprint of the
tests from `chips-approvals`, so make that code public there. Do not copy it. `main.rs` gives both
commands the list of the plugins that find tests, as it gives it to the approvals.

`sha256_hex` of the core takes each thing that Rust can read from. So you can count the lines while
it makes the fingerprint, and you read each file one time.

On Windows, `canonicalize` gives `\\?\C:\house` for `C:\house`, and `\\?\UNC\host\house` for
`\\host\house`. Change it back before you compare.

**Is there an easy way to be wrong?**

Somebody adds one line at the top of `src/door.rs`. The code does the same as before. Is the trace
still good? Look at line 9 of the new file.

And what does your program say about a report that stops in the middle, because the disk was full?

**Check it with a tool that knows nothing about chips**

One case has a report that `cargo llvm-cov` wrote, a coverage tool for Rust. [Check your program by
hand](../README.md#check-your-program-by-hand) says how to start `chips`. Start these commands in
the folder of the repository. On Windows, use Git Bash:

```sh
cd days/21-which-lines-does-a-test-run/cases/a-report-of-cargo-llvm-cov/files
grep -E '^(SF|DA)' coverage.info
chips trace . RQ-one-door coverage.info
sha256sum src/door.rs
cd -
```

Each `DA` with a count of more than 0 is in the trace, and no other one. The fingerprint is the same
as that of `sha256sum`.

Do you have `cargo llvm-cov`? Then try your own project. Give it only the tests of one requirement,
each with its full name, such as `door::tests::it_opens`. Without `--exact`, each test with that
text in its name runs too:

```sh
cargo llvm-cov --lcov --output-path target/coverage.info -- --exact door::tests::it_opens
```

Some things have no case, so check them yourself: on Windows, a report with the full path of the
folder, with a small and a large letter for the drive; a file larger than 64 MiB; a file that chips
has no permission to read; and the reason in a message.

## New today: a map, and not a proof

**One run for each requirement.** A coverage report does not say which test ran a line. So run only
the tests of one requirement, and make its trace directly after. chips cannot check this. Run all
the tests, and each requirement gets all the lines. Change the code between the run and the trace,
and the trace is wrong. Some tools add a new run to the old counts, so delete those first. [One Run
for Each Requirement](../../docs/epics/trace/decisions/DD-one-run-for-each-requirement.md) says why
we take that price.

**A line that ran is not a line that was checked.** A test can run each line and ask nothing about
the result. So a trace says where to look. It never says that the code is right. That is why [nobody
signs it](../../docs/epics/trace/decisions/DD-trace-is-not-signed.md), and no gate reads it.

**Current is not a new run.** chips compares only the files in the trace and the files with a tag.
Another file can also change which lines run, such as `Cargo.toml`, a file with data or a helper
with no tag. Then chips still says `current`.

Look at a line that is not in the trace. Why is it there? Perhaps a test is missing, and perhaps
nobody needs the line.

**New words:** [coverage report](../../docs/dictionary/coverage-report.md),
[trace](../../docs/dictionary/trace.md)

**The idea behind it:** [dynamic analysis](../../docs/concepts/dynamic-analysis.md)

**Requirements of this day**

- [The Check Refuses Another
  Form](../../docs/epics/trace/requirements/RQ-check-trace-refuses-another-form.md)
- [The Check Takes a Folder and a
  Trace](../../docs/epics/trace/requirements/RQ-check-trace-takes-two-words.md)
- [Common Tools Give the Same
  Trace](../../docs/epics/trace/requirements/RQ-trace-agrees-with-common-tools.md)
- [A Trace Counts the Lines That
  Ran](../../docs/epics/trace/requirements/RQ-trace-counts-the-lines-that-ran.md)
- [There Is No Answer About a Trace for Unclear
  Files](../../docs/epics/trace/requirements/RQ-trace-has-no-answer-for-unclear-files.md)
- [A Trace Has One Form](../../docs/epics/trace/requirements/RQ-trace-has-one-form.md)
- [A Trace Is Old When a File or a Test
  Changed](../../docs/epics/trace/requirements/RQ-trace-is-old-when-a-file-changed.md)
- [No Trace Without a Test and a
  Line](../../docs/epics/trace/requirements/RQ-trace-needs-a-test-and-a-line.md)
- [Each File That Ran Is in the
  Folder](../../docs/epics/trace/requirements/RQ-trace-needs-files-in-the-folder.md)
- [Trace Refuses an Unclear
  Report](../../docs/epics/trace/requirements/RQ-trace-refuses-an-unclear-report.md)
- [The Command Takes a Folder, an Id and a
  Report](../../docs/epics/trace/requirements/RQ-trace-takes-three-words.md)

**Decisions of this day**

- [The Coverage Report Is LCOV](../../docs/epics/trace/decisions/DD-coverage-report-is-lcov.md)
- [One Run for Each
  Requirement](../../docs/epics/trace/decisions/DD-one-run-for-each-requirement.md)
- [Nobody Signs a Trace](../../docs/epics/trace/decisions/DD-trace-is-not-signed.md)
