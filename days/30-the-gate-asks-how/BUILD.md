# Who wrote the code of day 30

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | `claude-sonnet-5-6`, a player who solved the day. `claude-opus-5-6`, one critic who planted errors |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | `claude-opus-5-6`, two times. One of the two also led the work on the puzzle |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the day from its text, and passed each case that runs on
Windows at the first run. The critic planted 181 errors in our own build, and 27 of them passed the
cases of this day. For 17 of them there are 15 more cases. The cases of older days find three
others. Four others are no mistakes. One has the same mistake as our own build, which comes next.
Two read a file too often, and the page says that no case can show this.

The critic also found a mistake in our own build, which nobody had seen. When two wrong names have
the same line, the full gate must print that line two times. Our build printed it one time. Two of
the new cases show this. The day has 193 cases now. We also wrote 85 wrong programs on purpose, and
the cases catch all of them.

**The build, 2027-01-03.** Haiku made 2 tries, and each one passed all the cases.

- **Try 1** is a third gate question, in the crate `chips-shown`. The approvals and this question
  share one result for the tests. Haiku kept two equal lines of one question, which our own first
  build did wrong.
- **The reviewers found no wrong answer.** One of them made 960 random repositories. With no folder
  `chips.byhand`, the programs from before and after the change gave the same answer. With the
  folder, each answer was the one that the reviewer's own program expected.
- **They found comments that were not complete,** and no unit test for the new question.
- **Try 2** adds four unit tests and repairs the comments. Haiku broke three rules on purpose, and
  saw a test fail for each one. No answer of chips changed.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 30 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 5506 pass. 354 of them run only on Linux. |
| A second program, in 3,038 random runs | Python, on Ubuntu 24.04 | The same answer each time. It also compares the full gate with `chips shown` and with the older gates |
| How often chips opens each file, and a file that it has no permission to read | On Ubuntu 24.04, as a user who is not root | One time for each file, for try 1. No answer for a test or a file by hand, and the gate of day 13 still says yes |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**What nobody tested.** A file that another program changes while chips reads it. No person has read
the code yet.

## The receipts of this day

Seven receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips),
one for each requirement of this day. One more is new, because [a requirement of day
20](../../docs/epics/approval/requirements/RQ-approval-is-for-each-requirement.md) has other words
now. The build of day 29 wrote them for the build of try 2, made with `cargo build --release` on
Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
