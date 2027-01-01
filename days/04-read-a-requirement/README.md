# Day 4: read a requirement

For three days, chips knew nothing but bytes. But a fingerprint and a signature are only useful when
they are about something: a **requirement**. Today chips opens one for the first time.

You have seen many of them. Each requirement of this repository has this form:

```text
---
id: RQ-one-door
title: The House Has One Door
---
The house has one door.
```

The lines between the two `---` are the **header**. It looks like nothing: split at the colon, done.
Now think about this header:

```text
---
id: RQ-one-door
title: The House Has One Door
id: RQ-two-doors
---
```

Which requirement is this? One tool takes the first id, and another tool takes the last one. Both
print an id and look happy. A tester shows that the house has one door, and the report says that it
has two. No tool made an error that a person can see.

The way out is to **refuse**. A tool that people trust does not guess, and it does not repair.

**Your task**

- `chips read <file>` prints the id, two spaces, the title and one line end, and ends with 0.
- The first line is `---`. Then come one line `id: <id>` and one line `title: <title>`, in any
  order. Then comes a line `---`. One space is after the colon. Nothing else is in the header: no
  other name, no empty line, no comment, and no space at the start or the end of a line. Line ends
  are those of Unix or of Windows.
- An id is `RQ-` and one or more words, with one `-` between them. A word has only `a` to `z` and
  `0` to `9`.
- A title is not empty. [The requirement about
  YAML](../../docs/epics/requirement/requirements/RQ-yaml-reads-the-same-header.md) has the full
  list of what cannot be in it.
- After the header comes the text. It has at least one character that is not a space, a tab or a
  line end (`\n` or `\r`). A second header in the text is only text.
- The file is in UTF-8 and has at most 1 MiB. Day 1 says which files chips opens, and that stays
  true.
- When something is not so, chips refuses the document. It ends with 3, and standard output stays
  empty.
- chips stops at the first line that is wrong, and standard error has `<file>:<line>:`, a space and
  a reason. The first line has the number 1, also in an empty file. A second id is wrong on its own
  line. `<file>` is the name as typed.
- When no line is wrong but something is missing, standard error has `<file>:`, a space and a
  reason. A file that is not UTF-8, or is too large, has no line number either. chips checks that
  before it reads a line.
- With another number of names, chips ends with 2 and standard error shows `chips read <file>`.
- `chips read --help` shows `chips read <file>` on standard output and ends with 0.

**Check it with a tool that knows nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash.

YAML is a common way to write names and values in a text, and many tools read it. The header is a
small part of YAML. So a YAML reader must find the same id and the same title. With Python and
PyYAML, for the requirement `door.md`:

```sh
python3 -c 'import sys, yaml
text = open(sys.argv[1], encoding="utf-8").read()
print(yaml.load(text[4:].split("\n---\n")[0], yaml.BaseLoader))' door.md
```

YAML accepts more than chips does. For the example with two ids, PyYAML takes the last one and says
nothing.

Then try chips on this repository. It must read each requirement. chips takes one file at a time, so
use a loop. It prints the names of the files that chips refuses:

```sh
for f in ../../docs/epics/*/requirements/*.md; do chips read "$f" || echo "refused: $f"; done
```

Some things have no case: a large file, the reason in a refusal, and random documents. So check them
yourself.

**The proof**

You can leave the proof out, because no case needs it.

"No document makes the reader crash" is a promise about each document that anybody can ever write.
Cases cannot show that. [PROOF.md](PROOF.md) says which two small functions the proof needs.

## New today: write a requirement

chips can now read a requirement. It cannot see if the requirement is a good one. That is still your
work, so ask these questions:

1. **What would show that this is false?** "chips is fast" has no answer. "chips hashes a file of 1
   GiB with less than 64 MiB of memory" has one.
2. **Is it one subject?** When one half can be true and the other half false, write two.
3. **Does it say what, and not how?** "chips uses a loop" is about the code. The next builder can do
   it in another way.
4. **Does each word have one meaning?** For chips, look in [the
   dictionary](../../docs/dictionary/README.md). For your own project, start a list of words.

Write one about your own project, and give it to `chips read`. Then give it to a friend and ask the
first question.

**New words:** [header](../../docs/dictionary/header.md), [id](../../docs/dictionary/id.md)

**The ideas behind it:** [proof and test](../../docs/concepts/proof-and-test.md),
[grammar](../../docs/concepts/grammar.md)

**Requirements of this day**

- [The Header Has One Id and One
  Title](../../docs/epics/requirement/requirements/RQ-header-has-one-id-and-one-title.md)
- [Only the First Header
  Counts](../../docs/epics/requirement/requirements/RQ-only-the-first-header-counts.md)
- [Read Prints the Id and the
  Title](../../docs/epics/requirement/requirements/RQ-read-prints-id-and-title.md)
- [Read Takes One File](../../docs/epics/requirement/requirements/RQ-read-takes-one-file.md)
- [No Document Makes the Reader
  Crash](../../docs/epics/requirement/requirements/RQ-reader-never-crashes.md)
- [A Refusal Names the Line](../../docs/epics/requirement/requirements/RQ-refusal-names-the-line.md)
- [A Requirement Has a
  Statement](../../docs/epics/requirement/requirements/RQ-requirement-has-a-statement.md)
- [The Id of a Requirement Has One
  Form](../../docs/epics/requirement/requirements/RQ-requirement-id-has-one-form.md)
- [An Unclear Document Has No
  Answer](../../docs/epics/requirement/requirements/RQ-unclear-document-has-no-answer.md)
- [YAML Reads the Same
  Header](../../docs/epics/requirement/requirements/RQ-yaml-reads-the-same-header.md)

**Decisions of this day**

- [The Header Is a Small Part of
  YAML](../../docs/epics/requirement/decisions/DD-header-is-a-small-part-of-yaml.md)
