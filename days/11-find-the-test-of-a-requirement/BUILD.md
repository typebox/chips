# Who wrote the code of day 11

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | Two times `claude-sonnet-5-6`: a critic, and a player who solved the day |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | Two times `claude-opus-5-6`, which did not know what the judge had found |
| Changes to the code by somebody else | None |

**Before the build, 2026-12-31.** The critic tried 120 wrong programs, and some of them passed the
first 155 cases. The puzzle got 21 more cases. Both readers found a false sentence: the messages of
Cucumber and chips do not always agree. The puzzle now says what does agree. Nobody changed the
puzzle or a case between the start and the end of the build.

**The build, 2026-12-31.** Haiku needed 2 tries. Try 1 passed all the cases. The judge then found
errors that no case shows:

- A tag that is repeated many times was copied for each scenario. A file of 60 KB needed 1 GB of
  memory, and with a file of 240 KB chips stopped with no answer. The solution of the judge had the
  same error.
- About 450 folders, each in the one before, stopped chips on Windows. This error came from day 9.
- Two messages had a reason that was not exact.

Haiku repaired them in try 2, and made one function from code that was there two or three times. The
judge ran these checks on try 2, after the builder stopped.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 11 | Rust 1.100.1, on Windows x86_64 and on Ubuntu 24.04 x86_64 | All 1102 pass |
| The parser of Cucumber, on 7500 random files | Gherkin 41.0.0 for .NET, on Windows 11 | The same scenarios and tags for each file that both read |
| A model in Python, on 7020 random folders | Ubuntu, as root and as another user | The same answer each time. The folders have links, unclear names and parts with no access. |
| The random tests of days 9 and 10 again | Ubuntu, as root and as another user | All right. The walk through the folders is a shared one now. |
| A file of almost 1 MiB with 65000 tags and 65000 scenarios | Ubuntu, with a limit of 1 GB | 0.15 seconds, 15 MB |
| 1500 folders, each in the one before | Windows 11 | The right answer |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

On Windows, the judge also gave try 1 a junction in `features`, which chips refused, and a junction
as `features`, which it read. Nobody tested a symbolic link on Windows. Nobody ran the scenarios
with Cucumber itself, only its parser.

## The receipts of this day

Ten receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips). The
build of day 10 wrote them for the build of try 2, made with `cargo build --release` on Ubuntu 24.04
x86_64. One requirement has no case, so it has no receipt: the one about links. Nobody signed the
receipts yet.
