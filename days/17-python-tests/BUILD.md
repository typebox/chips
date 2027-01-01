# Who wrote the code of day 17

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | Two times `claude-sonnet-5-6`: a critic, and a player who solved the day |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | Two times `claude-opus-5-6`, which did not know what the judge had found |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the day from the text. The critic found a real mistake: a
line with only a `\` and no space before it does not give the indentation in Python, but our rule
said that it does. This is corrected. We also took out a rule for names of characters such as
`\N{BULLET}`, because it changes no answer. We wrote 106 wrong programs on purpose, and the cases
catch all of them.

**The build, 2027-01-01.** Haiku made 3 tries, and each one passed all the cases that it had.

- **Try 1** is the command. **Try 2** adds unit tests. The random test then found three other
  answers in strange files. Haiku followed the rules there, and two of our own judges did not. We
  corrected the judges and added cases.
- The reviewers found no wrong answer in try 2. But one file of 1 MiB with 40 classes in each other,
  each with the same 300 tags, needed 33 seconds. Three unit tests passed also when chips read no
  code in strings. Some messages did not say what to correct.
- **Try 3** repairs all of that. The judge now has a file of this kind too.

Three of the cases are newer than the build. Haiku did not see them, and its build passes them.

The judge ran these checks on try 3.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 17 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 2691 pass. 128 of them run only on Linux. |
| A second program with the same rules, on 10840 random files | Ubuntu 24.04 and Windows 11 | The same answer each time |
| The parser of Python, on the 5252 of these files that it can read | Python 3.12.3 and 3.13.15 | The same tests, on the same lines |
| The parser of Python, on 480 files made from its own library, with tags that we put in | Python 3.13.15, Windows 11 | The same tests, on the same lines |
| 53 kinds of files with up to 1 MiB of strange text, such as only `(`, and 3000 files with 90000 tests | Ubuntu 24.04 and Windows 11 | At most 3 seconds each |
| Files and folders with no permission, links, a pipe and a full disk | Ubuntu 24.04, not as root | All right |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**What we know and left.** Some forms of a tag are right for Python, but chips refuses them, such as
a string with an `r` before it. A file with many tests and many different ids gives a long list, and
the time to print it grows with the list.

**What nobody tested.** Nobody ran pytest itself on a test with this marker. The versions of Python
here have no strings with a `t`, so only the second program checked those. No person has read the
code yet.

## The receipts of this day

Eleven receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips),
one for each requirement with a case. `RQ-python-parser-reads-the-same-tags` has no case, because
its judge is the parser of Python, so it has no receipt. The build of day 16 wrote the receipts for
the build of try 3, made with `cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the
receipts yet.
