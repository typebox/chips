# Who wrote the code of day 21

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | `claude-sonnet-5-6`, a player who solved the day. `claude-opus-5-6`, one reviewer who planted errors and one critic |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | Two times `claude-opus-5-6`. The two did not know of each other |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the cases that run on Windows at the first run, and failed
one on Linux, where the text was not clear. The reviewer planted 40 errors in a build that was
right, and 30 of them passed the cases. So the day got more than 25 new cases. We also wrote 73
wrong programs on purpose, and the cases catch all of them.

**The build, 2027-01-01 and 2027-01-02.** Haiku made 2 tries, and each one passed all the cases.

- **Try 1** is the crate `chips-trace` with both commands. It takes the fingerprint of the tests
  from the approvals of day 20.
- **Two reviewers found wrong answers in try 1**, each one alone. chips had no permission to list a
  folder, and it said that the file is not there. So it called a trace old and did not say that it
  has no answer. And with links in the path of `<folder>`, chips followed them with code of its own.
  On Linux it took the file of another folder. No case shows the two.
- **Try 2** repairs both. Two calls of the standard library take the place of the code for the
  links. A trace that stops in the middle of a line now gets the number of that line. One unit test
  failed on Linux, and nobody saw it, because Haiku works on Windows. It is correct now, and there
  are more unit tests.

The judge ran these checks on try 2.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 21 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 3684 pass. 204 of them run only on Linux. |
| A second program, on 3,768 random houses, reports and traces | Python, on Ubuntu 24.04 | The same answer each time |
| A folder with no permission, and a folder with other capitals in its name | Windows 11 | Both right |
| A report with 10,000 files in one folder | Windows 11, a debug build | 30 seconds |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

A reviewer also gave try 1 reports of exactly 64 MiB, in a release build on Windows. They took less
than 2 seconds and at most 359 MiB of memory.

**What we know and left.** chips does not see which tests ran, so it believes the person who made
the report. It takes the fingerprints when it makes the trace, and not at the run.

**What nobody tested.** A `<folder>` with a short 8.3 name or on a `subst` drive was wrong in try 1.
Try 2 uses the call that knows both, but nobody ran it there. That chips never asks the clock is
checked only in the code. No person has read the code yet.

## The receipts of this day

Eleven receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips),
one for each requirement. The build of day 20 wrote them for the build of try 2, made with
`cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
