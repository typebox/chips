# Who wrote the code of day 15

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | Two times `claude-sonnet-5-6`: a critic, and a player who solved the day |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | Two times `claude-opus-5-6`, which did not know what the judge had found |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the day on the first run. The critic wrote a second program
from the documents, and it agreed with the cases. It also found rules that no case showed, so the
puzzle got seven more cases and clearer sentences. We wrote 66 wrong programs on purpose, and the
cases catch all of them.

**The build, 2027-01-01.** Haiku made 4 tries, and each one passed all the cases. Try 1 has the
code, and tries 2 and 3 add tests to it. Then the judge and the two reviewers found no wrong answer,
but they found faults around the answers:

- chips refused its own repository. A test of `chips-tag` had the tag `RQ-one-door`, which is only
  an example in our documents.
- That test proved nothing. It passed also when the attribute took the body of the test away.
- Three comments in the code were not true.
- Three messages did not say what to correct.
- Some code was not needed, and some names had another meaning in our dictionary.

Haiku got this list, and try 4 repairs all of it. The judge ran these checks on try 4.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 15 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 2064 pass. 106 of them run only on Linux. |
| A second program with the same rules, on 238360 random files | Ubuntu 24.04 | The same answer each time |
| `proc-macro2` and `syn`, the parsers for Rust, on 1390 files of public crates with tags that we put in | Windows 11 | The same 4108 tags, on the same lines |
| The same parsers, on 2809 random files that they can read | Windows 11 | The same 1359 tags |
| 31 files of 1 MiB with strange text, such as only `#[`, and 3000 files with 90000 tests | Ubuntu 24.04 | At most 3 seconds each |
| Files and folders with no permission, links, a pipe and a full disk | Ubuntu 24.04, not as root | All right |
| `cargo test`, on seven tests with the attribute of `chips-tag` | Rust 1.100.1, Windows | All seven run, as before |
| `chips rust-tests .` on this repository | Windows 11 | It lists the one test that has a tag |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**What we know and left.** chips keeps each file with a tagged test in memory until it has the list.
300 such files of 1 MiB need about 315 MiB.

**What nobody tested.** The rule for the name of a test is our own, and no parser can judge it. No
person has read the code yet.

## The receipts of this day

Eight receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips),
one for each requirement with a case. The build of day 14 wrote them for the build of try 4, made
with `cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
