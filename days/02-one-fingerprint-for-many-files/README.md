# Day 2: one fingerprint for many files

On day 1 you gave one file a fingerprint. A program is many files. Can one fingerprint stand for all
of them?

You could put all the bytes in one long row and hash that. Try it with two files that hold `ab` and
`c`, and then with two files that hold `a` and `bc`. The long row is `abc` both times. Two different
sets of files, one fingerprint: that is a lie. You lose the borders between the files, and you lose
their names.

So first write a **list**: one line for each file, with its fingerprint and its name. Then hash the
list. The list needs one form and one order, or two people with the same files get two answers. "By
the alphabet" is not an order: ask a German and a Swedish computer where `ö` goes. Bytes have one
order everywhere.

Then two people can compare a full release with one short text. The later days do not use this list,
because their build is one file.

**Your task**

- `chips hash-list <file>...` takes one name or more. It prints the fingerprint of the list, 64
  characters and one line end, and ends with 0.
- The list has one line for each file: the fingerprint of day 1, two spaces, the name, and one line
  end (`\n`). The lines are in the order of the bytes of the names in UTF-8. So `B` comes before
  `a`, and `é` comes after `z`.
- The order in which you give the names does not matter.
- A name goes into the list as you typed it. `a.txt` and `./a.txt` are two names.
- A name can have any length, and a name that starts with `-` is a name like each other one. `-` is
  the file with that name, and not standard input.
- chips refuses an empty name, a name that is there two times, and a name that is not UTF-8. It also
  refuses a name with a line end (`\n` or `\r`) or a `\` in it. It never changes a name to make it
  fit. On Windows, type `/` between folders.
- A refused name, or no name, is a wrong command line. It ends with 2, and standard error shows
  `chips hash-list <file>...`. chips looks at all the names before it reads a file.
- For each file, all of day 1 stays true. When one of them has no answer, the list has no answer.
  Then chips ends with 3, and standard output stays empty. Standard error names at least one such
  file.
- `chips hash-list --help` shows `chips hash-list <file>...` on standard output and ends with 0.
  This is only for `--help` alone. Next to another name, it is a name.

**Check it with a tool that knows nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash.

`sha256sum` writes the same list. Give it the names in the order of their bytes. The last two
commands must give the same fingerprint:

```sh
printf one > a.txt
printf two > B.txt
sha256sum --text B.txt a.txt

sha256sum --text B.txt a.txt | sha256sum
chips hash-list a.txt B.txt
```

It writes a line in another way when a name has a line end or a `\` in it. chips refuses those
names, so the two always agree. For names that start with `-`, put `--` before the names. For the
file `-`, add `< ./-` too, because `sha256sum` reads standard input for that name.

A large file has no case, so check it yourself. The case for a name that is not UTF-8 runs only on
Linux.

**The proof**

This day also has a proof. You can leave it out, because no case needs it. Cases show some names. A
proof looks at each name, up to a set size. [PROOF.md](PROOF.md) says what the proof shows, and
which function it needs.

## New today: one requirement, three readers

"The list is in the order of the bytes" is short and exact. But one reader asks why, an engineer
asks what can go wrong, and a business analyst asks what it means for a release. When all the
answers are in the requirement, it is not short and exact any more.

So each document has three **lenses**: why, engineer and business analyst. A lens explains, and it
never changes the requirement. When the two do not agree, the lens is wrong. Read [the lenses of the
order of the list](../../docs/epics/file-list/lenses/RQ-list-order-is-bytes.md) first.

Lenses have their own files, and this day shows the reason. A changed byte gives a new fingerprint.
A better explanation must not change the fingerprint of the requirement.

The documents of days 0 and 1 have lenses too. Go back and read some of them.

**New words:** [lens](../../docs/dictionary/lens.md), [proof](../../docs/dictionary/proof.md),
[proof tool](../../docs/dictionary/proof-tool.md)

**The ideas behind it:** [canonical form](../../docs/concepts/canonical-form.md), [proof and
test](../../docs/concepts/proof-and-test.md), [oracle](../../docs/concepts/oracle.md)

**Requirements of this day**

- [All Names Are Checked Before a File Is
  Read](../../docs/epics/file-list/requirements/RQ-list-checks-names-first.md)
- [The List Has One Form](../../docs/epics/file-list/requirements/RQ-list-has-one-form.md)
- [The List Is All or Nothing](../../docs/epics/file-list/requirements/RQ-list-is-all-or-nothing.md)
- [The List Keeps Each Name as
  Typed](../../docs/epics/file-list/requirements/RQ-list-keeps-names-as-typed.md)
- [The List Is in the Order of the
  Bytes](../../docs/epics/file-list/requirements/RQ-list-order-is-bytes.md)
- [The List Refuses the Same Name
  Twice](../../docs/epics/file-list/requirements/RQ-list-refuses-a-name-twice.md)
- [The List Refuses an Unclear
  Name](../../docs/epics/file-list/requirements/RQ-list-refuses-unclear-names.md)
- [Two Different Lists Never Give One
  Text](../../docs/epics/file-list/requirements/RQ-two-lists-never-one-text.md)

**Decisions of this day**

- [The List Follows sha256sum](../../docs/epics/file-list/decisions/DD-list-follows-sha256sum.md)
- [Kani Proves Small Steps](../../docs/epics/foundations/decisions/DD-kani-proves-small-steps.md)
- [Lenses Have Their Own
  Files](../../docs/epics/foundations/decisions/DD-lenses-have-their-own-files.md)
