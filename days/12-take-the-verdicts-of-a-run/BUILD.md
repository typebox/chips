# Who wrote the code of day 12

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | Two times `claude-sonnet-5-6`: a critic, and a player who solved the day |
| Code | `claude-haiku-5-5`, in three rounds |
| Review of the code | Two times `claude-opus-5-6`, which did not know what the judge had found |
| Changes to the code by somebody else | None |

**Before the build, 2026-12-31.** The critic tried about 140 wrong programs, and some of them passed
the first 226 cases. One compared only the length of a file, and another one did not count a hook
that was skipped. The puzzle got 36 more cases, and clearer sentences where both readers had to
guess. Nobody changed the puzzle or a case between the start and the end of the build.

**The build, 2026-12-31.** Haiku needed 3 tries. Try 1 passed all the cases, and it took 19 minutes.
The judge then found errors that no case shows:

- With a broken report, a test that failed could count as a pass. This happened when two scenarios
  were on one line, or when a `pickle` had an id too few or too many. We know no tool that writes
  such a report.
- 200 requirements for one scenario with 100000 rows needed 52 seconds.
- Some reasons did not name the field, or were not true. Three comments were not true.

Haiku repaired them in try 2. One new message then showed an id as it was in the report, and an id
with a line end made two lines of it. The solution of the judge had the same error. Try 2 also
accepted `1e30` as the number of a line, because the judge had asked for it in an unclear way. Try 3
repaired both. The judge ran these checks on try 3, after the builder stopped.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 12 | Rust 1.100.1, on Windows x86_64 and on Ubuntu 24.04 x86_64 | All 1364 pass |
| The second report of Reqnroll (TRX), for 240 random scenarios | Reqnroll 3.3.4 with xUnit 2.9.3, on Windows 11 | The same tests passed. Only a scenario with no step is different, as the puzzle says. |
| A model in Python, on 7200 random reports | Windows 11 and Ubuntu | The same answer each time. Many of the reports are damaged. |
| The random test of day 11 again, on 2040 folders | Ubuntu, not as root | All right. `chips tests` uses the new function too. |
| 100 requirements for one scenario with 100000 rows | Windows 11 | About 2 seconds |
| A report of 64 MiB, and one with a byte more | Windows 11 | chips reads the first one and refuses the second one |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**What nobody tested.** Nobody gave chips a report of Cucumber itself, only reports of Reqnroll and
reports that a program made. One limit is known: a report of 60 MiB with millions of very small
values can need almost 6 GB of memory.

## The receipts of this day

Ten receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips), one
for each requirement. The build of day 11 wrote them for the build of try 3, made with `cargo build
--release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
