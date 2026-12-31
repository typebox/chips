# Who wrote the code of day 13

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | Two times `claude-sonnet-5-6`: a critic, and a player who solved the day |
| Code | `claude-haiku-5-5`, in three rounds |
| Review of the code | Two times `claude-opus-5-6`, which did not know what the judge had found |
| Changes to the code by somebody else | None |

**Before the build, 2026-12-31.** The player solved the day on the first run. The critic tried 40
wrong programs, and 25 of them passed the cases. The puzzle got more cases, clearer sentences, and a
new file for a case that says how many lines an answer has.

At the same time, the older days got cases for pipes, devices, links, a full disk and names that are
not UTF-8. The build of days 1 to 12 passed all of them with no change.

**The build, 2027-01-01.** Haiku needed 3 tries. Try 1 passed all the cases, and it took 16 minutes.
The gate itself had no wrong answer. But the two reviewers found faults in the parts that it shares
with older days:

- On Windows, the folder `notes.` opens as the folder `notes`. So the gate said yes, and it never
  saw a requirement in the other folder that had no receipt.
- Two lines for the lock could come in the order in which the computer lists a folder.
- `chips save` made a fingerprint a second time, and one function repeated another one.

No requirement said what to do with a name such as `notes.`. So day 9 got a new rule: chips refuses
a name that ends with a dot or a space. Days 9, 10 and 11 got seven new cases, after try 1 and before
try 2. Nobody changed the puzzle or the cases of day 13 between the start and the end of the build.

Try 2 repaired all of this. With two kinds of unclear names in one folder, its message still
depended on the order of the computer. It also had a rule for the name of the lock that no document
asks for. Haiku said so in its report. Try 3 repaired both. The judge ran these checks on try 3,
after the builder stopped.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 13 | Rust 1.100.1, on Windows x86_64 and on Ubuntu 24.04 x86_64 | All 1634 pass. 89 of them run only on Linux. |
| `sha256sum` and `ssh-keygen -Y verify`, on 1795 random repositories | Ubuntu 24.04, not as root | The same answer each time: 578 times yes |
| How often chips opens each file | `inotify` on Ubuntu 24.04 | One time. The gate also gives its answer on a computer with no network. |
| A build of 1 GiB | Ubuntu 24.04 | 18 MiB of memory |
| The same build with another last byte, and 300 requirements | Windows 11 | 300 times "this is not the build of the receipt" |
| Links, pipes, devices, closed files and a full disk | Ubuntu 24.04, not as root | 27 checks, all right |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**What nobody tested.** Nobody changed a file while the gate reads it. The gate opens each file one
time, so it cannot check one text and use another one. But it does not see that a file changed after
that. And no person has read the code of the core yet.

## The receipts of this day

Seven receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips),
one for each requirement with a case. The build of day 12 wrote them for the build of try 3, made
with `cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet. So today the
gate says no for chips itself, and that is right.
