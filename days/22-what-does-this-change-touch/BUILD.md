# Who wrote the code of day 22

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | `claude-sonnet-5-6`, a player who solved the day. `claude-opus-5-6`, one reviewer who planted errors and one critic |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | Two times `claude-opus-5-6`. The two did not know of each other |
| Changes to the code by somebody else | None |

**This day came late.** Days 23 and 24 were built before it, because they do not need it. So Haiku
had the code of both days when it wrote this one. Day 23 reads a folder of traces already, and Haiku
moved that code to where both days can use it. Somebody who plays the days in order writes that part
here. The cases of days 23 and 24 did not change, and the code still passes them.

**Before the build.** The player solved the day from its text, with the code of days 0 to 21 and no
later day. Three cases failed at the first run, and the reason was one sentence of the puzzle that
was not clear. The reviewer planted about 160 errors, and about 100 of them were caught. Some of the
others change nothing. There were 192 cases then, and there are 240 now. We also wrote 83 wrong
programs on purpose, and the cases catch all of them.

**The build, 2027-01-02.** Haiku made 2 tries, and each one passed all the cases.

- **Try 1** is the crate `chips-touched`.
- **No case showed the one wrong answer.** A file must be in a diff one time. When it was there
  again, and the next line was wrong too, chips named the second wrong line, and not the first one.
  The second program found it 2 times in 4,860 runs, and a reviewer found it too. The cases were
  locked, so a unit test holds it now.
- **The reviewers found slow code.** Each new file made chips list its folder again, and each
  changed line made it read the whole list of lines that ran.
- **Try 2** repairs these points, and some smaller ones.

The judge ran these checks on try 2.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 24 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 4254 pass. 244 of them run only on Linux. |
| A second program, on 5,325 random runs | Python, on Ubuntu 24.04 | The same answer each time |
| The second program of day 23, on 7,894 random questions | Python, on Ubuntu 24.04 | The same answer each time |
| A diff with 40,000 hunks, and one with 4,000 new files | A debug build, on Ubuntu 24.04 | Each one needs less than a second |
| The 4,000 new files again, with both tries | Debug builds, on Windows | Try 1 needs about 17 seconds, and try 2 about 2 |
| A file of a trace that chips cannot read | By hand, on Ubuntu 24.04 | No answer, and chips names the file |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**What we know and left.** chips holds the whole diff in memory. A diff of almost 64 MiB with only
new lines needed 1.6 GB in try 1.

**What nobody tested.** Nobody ran this on macOS. Nobody used it on a real change of chips, because
chips has no traces of its own tests yet. No person has read the code yet.

## The receipts of this day

Nine receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips), one
for each requirement. The build of day 24 wrote them for the build of try 2, made with
`cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
