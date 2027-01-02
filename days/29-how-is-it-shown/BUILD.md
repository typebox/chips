# Who wrote the code of day 29

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | `claude-sonnet-5-6`, a player who solved the day. `claude-opus-5-6`, one critic who planted errors |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | `claude-opus-5-6`, two times. One of the two also led the work on the puzzle |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the day from its text, and passed each case that runs on
Windows at the first run. The critic planted 147 errors in a build that was right, and 31 of them
passed the cases on Windows. Four of these change no answer, and some can show only on Linux. For
the others there are 15 more cases, and two errors stay that no case shows: `\r` at the end of a
line of standard error, and a report with a name that we did not think of. The critic also found one
input for which the text had two correct answers, and the page did not say what Git on Windows does
to a file by hand. The day has 238 cases now. We also wrote 100 wrong programs on purpose, and the
cases catch all of them.

**The build, 2027-01-03.** Haiku made 2 tries, and each one passed all the cases.

- **Try 1** is the crate `chips-shown`. `chips-approvals` now gives the list of each language alone,
  and the approvals join these lists as before. `chips-core` reads a file by hand.
- **The reviewers found no wrong answer.** One of them compared 1,260 random repositories with a
  second program. They also ran 4,629 older cases with the program from before and after the change.
  Each answer was the same, but for the help of day 0, which has a new line.
- **They found comments that were not true,** such as one that named the wrong half of a command.
- **Try 2** repairs these comments, sorts nothing two times, and adds a test. Two messages have
  clearer words. No other answer of chips changed.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 29 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 5313 pass. 337 of them run only on Linux. |
| A second program, in 1,194 random runs | Python, on Ubuntu 24.04 | The same answer each time. It also compares the answer with the four commands that find tests, and with `chips approval` |
| How often chips opens each file, and a file that it has no permission to read | On Ubuntu 24.04, as a user who is not root | One time for each file. No answer for a requirement, a test or a file by hand. No change for a receipt |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**What nobody tested.** A file that another program changes while chips reads it. No person has read
the code yet.

## The receipts of this day

Nine receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips), one
for each requirement of this day. The build of day 28 wrote them for the build of try 2, made with
`cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
