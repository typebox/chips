# Day 23: ask the graph

An AI model wants to change line 5 of `src/door.rs`. Ben asks it: "Do you know what you can break?"
The model says that the change is small.

chips knows better. It has the requirements, the tests and the traces. But they are in many files,
and nobody reads many files before each small change.

**Your task**

Join them, and answer one question: **what is behind this line?**

`chips graph <folder> <traces> <file> <line>` prints the answer and ends with 0. `<traces>` is a
folder with the traces of day 21. Each one has the name `<id>.txt`.

The answer is JSON, because a program reads it. This is the one for line 5 of `src/door.rs`, in a
nicer form:

```json
{
  "graph": 1,
  "file": "src/door.rs",
  "line": 5,
  "unknown": [
    {
      "id": "RQ-back-door",
      "why": "missing"
    }
  ],
  "requirements": [
    {
      "id": "RQ-one-door",
      "because": [
        "code"
      ],
      "document": "docs/requirements/RQ-one-door.md",
      "tests": [
        {
          "file": "features/door.feature",
          "line": 4
        }
      ],
      "code": [
        {
          "file": "src/door.rs",
          "lines": [
            [
              4,
              6
            ],
            [
              9,
              9
            ]
          ]
        },
        {
          "file": "src/key.rs",
          "lines": [
            [
              1,
              3
            ]
          ]
        }
      ]
    }
  ]
}
```

The tests of `RQ-one-door` ran this line. Nobody knows if those of `RQ-back-door` ran it too,
because there is no trace.

chips itself prints it on one line, with no space outside of the strings and one `\n` at the end:

```json
{"graph":1,"file":"src/door.rs","line":5,"unknown":[{"id":"RQ-back-door","why":"missing"}],"requirements":[{"id":"RQ-one-door","because":["code"],"document":"docs/requirements/RQ-one-door.md","tests":[{"file":"features/door.feature","line":4}],"code":[{"file":"src/door.rs","lines":[[4,6],[9,9]]},{"file":"src/key.rs","lines":[[1,3]]}]}]}
```

**The answer**

The names are always there, and always in this order. Above you see all of them.

- `graph` is always 1. `file` is the path in `<folder>`, with `/`. `line` is the number.
- `unknown` has each requirement of `chips find` with no current trace, also when it has nothing to
  do with this file. `why` is `missing` with no trace, and `old` when `chips check-trace` says no
  about it.
- `requirements` has each requirement that is behind the line. `because` says why, with the words
  below.
- `document` is the path of the requirement. `tests` has the `file` and the `line` of each test, as
  `chips tests` and the commands of days 15 to 17 show them.
- `code` has each file of the trace, and not only the file of the question. `4-6 9` of a trace is
  `[[4,6],[9,9]]` here. With no current trace, `code` is `null`.

These are the words of `because`, in their order. There is always one or more:

- `document`: the file is the document of this requirement.
- `test`: the file has a test with its tag, on any line.
- `code`: its trace is current and has this line.

Requirements are in the order of `chips find`. Tests are in the order of the bytes of their paths,
and then of their lines. Files of `code` are in the order of the trace. When nothing is behind the
line, the list is `[]`, and chips also ends with 0.

In a string, `"` is `\"` and `\` is `\\`. Each other character that a path can have is there as it
is, in UTF-8.

**The traces**

- `<traces>` itself can be a link to a folder. chips does not look at a name in it that starts with
  a dot.
- Each other name in `<traces>` must be `<id>.txt`, and a regular file. Its text must have the form
  of a trace, for the same id.
- For each name that breaks this, there is one line on standard error, in the order of the bytes of
  the names. It starts with `<traces>/<name>: `, or with `<traces>/<name>:<number>: ` for a wrong
  line in the trace. chips checks the form of the whole trace first. Only when the form is right and
  the id is another one, that is line 2.
- Names that are not UTF-8 or that have a control character get one line together, also when there
  are many. It starts with `<traces>: `, and it comes first. This is also the line when chips cannot
  list the folder.
- A trace for an id that is not in the list must have the right form too. After that, it means
  nothing.

**The file and the line**

- `<file>` follows the same rules as the path of an `SF` on day 21. So it can have `\`, and it can
  be a full path in `<folder>`. When something is wrong, or when chips cannot read the file, there
  is one line that starts with `<file>: `.
- `<line>` has only digits, no 0 at the start, and at most 18 digits. When it is not so, chips ends
  with 2, with one line that starts with `line: `. chips checks this before it reads a file.
- When the file does not have this line, there is one line that starts with `<file>:<line>: `.

`<traces>`, `<file>` and `<line>` are in a message as they are on the command line.

**What comes first**

chips goes through these steps, and stops with 3 at the first one that has something to say:

1. `chips find` has no list: its messages.
2. A file with tests is unclear: the lines of `chips approval`.
3. The folder of the traces has something wrong.
4. The file or the line of the question is wrong.
5. chips cannot read a file that a trace names: one line for each such file, which starts with
   `<path>: `. They are in the order of the bytes of the paths. A trace for an id that is not in the
   list does not count here.

chips writes no file. With another number of words, it ends with 2 and standard error shows the
usage. `--help` as the only word shows the usage too, and ends with 0.

**If you write in Rust**

This day is a crate of its own, `chips-graph`. It shares most of its work:

- `chips-trace` knows the form of a trace, when it is current, and which file a path names. Make
  public what you need, and do not copy it. Day 22 reads a folder of traces too, with the same
  rules. So one reader is enough for both days.
- `chips-approvals` has the fingerprint of the tests, and the plugins that find tests give the line
  of each one.
- `serde_json` is in the build since day 12. Use it for the strings. A map of it can put the names
  in another order, so write the names in your own order.

Many traces name the same file. Read each file one time.

**Is there an easy way to be wrong?**

Delete one trace and ask again. Does the answer look as if the line is free now? An answer that
leaves something out must say so.

And change one letter in `src/door.rs`. Which requirement is still in the answer?

**Check it with a tool that knows nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`.
Start these commands in the folder of the repository. On Windows, use Git Bash:

```sh
cd days/23-ask-the-graph/cases/a-line-of-the-code/files
chips graph . traces src/door.rs 5 | python -X utf8 -m json.tool
grep -n open src/door.rs
cd -
```

Some things have no case, so check them yourself: a full path on Windows, a file that chips has no
permission to read, and the reason in a message.

## New today: a graph that says what it does not know

**A graph joins things.** A requirement has a document, a test has a tag, and a trace has lines.
Each of these days gave you one of them. Today you follow them from one end to the other, and you
can start at each end.

**An empty answer is dangerous.** "Nothing is behind this line" can be true. It can also mean that
somebody did not make a trace. So [the answer names what nobody
knows](../../docs/epics/graph/requirements/RQ-graph-names-what-nobody-knows.md), each time.

**The limits of the trace are here too.** The graph knows what a test ran one time. It does not know
what the line means, and a line with no test is in no trace. A coverage tool also does not count
each line. Line 1 of `src/door.rs` is `use crate::key;`: it is in no report, and the door needs it.
The same is true for a file such as `Cargo.toml`. So two empty lists do not say that you can delete
the line.

[Day 22](../22-what-does-this-change-touch/README.md) asks about a change, and today you ask about a
line. The traces behind both answers are the same.

**New words:** [graph](../../docs/dictionary/graph.md)

**The idea behind it:** [graph](../../docs/concepts/graph.md)

**Requirements of this day**

- [Common Tools Read the Same
  Answer](../../docs/epics/graph/requirements/RQ-graph-agrees-with-common-tools.md)
- [The Answer of the Graph Has One
  Form](../../docs/epics/graph/requirements/RQ-graph-answer-has-one-form.md)
- [The Graph Finds Each Requirement Behind a
  Line](../../docs/epics/graph/requirements/RQ-graph-finds-each-requirement.md)
- [The Graph Has No Answer for Unclear
  Files](../../docs/epics/graph/requirements/RQ-graph-has-no-answer-for-unclear-files.md)
- [The Graph Names What Nobody
  Knows](../../docs/epics/graph/requirements/RQ-graph-names-what-nobody-knows.md)
- [The Graph Needs a File and a Line That Are
  There](../../docs/epics/graph/requirements/RQ-graph-needs-a-file-and-a-line.md)
- [The Graph Reads a Folder of
  Traces](../../docs/epics/graph/requirements/RQ-graph-reads-a-folder-of-traces.md)
- [The Graph Takes a Folder, the Traces, a File and a
  Line](../../docs/epics/graph/requirements/RQ-graph-takes-four-words.md)

**Decisions of this day**

- [The Answer of the Graph Is JSON](../../docs/epics/graph/decisions/DD-graph-answer-is-json.md)
- [The Graph Is Made Each Time](../../docs/epics/graph/decisions/DD-graph-is-made-each-time.md)
