# Who wrote the code of day 23

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | `claude-sonnet-5-6`, a player who solved the day. `claude-opus-5-6`, one reviewer who planted errors and one critic |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | Two times `claude-opus-5-6`. The two did not know of each other |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the cases that run on Windows, all but one. That case needed
a rule that no text gave, and the text has it now. The reviewer planted 50 errors in a build that
was right, and 23 of them passed the cases. So the day got 15 new cases. We also wrote 43 wrong
programs on purpose, and the cases catch all of them.

**The build, 2027-01-02.** Haiku made 2 tries, and each one passed all the cases.

- **Try 1** is the crate `chips-graph`. The crate `chips-trace` now compares a trace with the files
  of today in one place, for `chips check-trace` and for `chips graph`.
- **A reviewer found one wrong answer in try 1**, on Windows. A trace can name a file such as
  `a?b.rs`, and Windows cannot hold such a name. So the file is not there, and the trace is old. But
  chips said that it cannot read the file, and gave no answer to any question. `chips check-trace`
  of day 21 had this fault too, and nobody saw it there.
- **Try 2** repairs that, in both commands. It also deletes code that was there two times, and
  corrects some comments.

The judge ran these checks on try 2.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 23 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 3821 pass. 221 of them run only on Linux. |
| A second program, on 7,836 random questions | Python, on Ubuntu 24.04 | The same answer each time |
| The second program of day 21, on 6,214 random houses, reports and traces | Python, on Ubuntu 24.04 | The same answer each time |
| A trace that names `k?y.rs`, and one that names `nul` | Windows 11 | `old`, as it must be |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

A reviewer also gave try 1 a house with 2000 requirements and their traces, in a release build on
Windows. The answers took between 2 and 7 seconds on a busy computer.

**What we know and left.** chips takes the fingerprint of a test file again for each requirement
that has a test in it. So many requirements in one large test file are slower than they must be.

**What nobody tested.** That chips never asks the clock is checked only in the code. No person has
read the code yet.

There was no day 22 then. Day 23 does not need it.

## The receipts of this day

Eight receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips),
one for each requirement. The build of day 21 wrote them for the build of try 2, made with
`cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
