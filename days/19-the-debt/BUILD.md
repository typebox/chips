# Who wrote the code of day 19

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | Two times `claude-sonnet-5-6`: a critic, and a player who solved the day |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | Two times `claude-opus-5-6`, which did not know what the judge had found |
| Changes to the code by somebody else | None |

**Before the build.** The player solved all the cases at the first run. They asked what happens to a
finding for a requirement that is not in the list, and no sentence said that. The critic found that
a gate question could have a folder with a name such as `chips.api-checks`. A build without that
gate question would say nothing about the folder. So now the name has an exact rule. The critic also
found that no case looked at the due date in the reason for a late debt. All of this is corrected.
We wrote 67 wrong programs on purpose, and the cases catch all of them.

**The build, 2027-01-01.** Haiku made 3 tries, and each one passed all the cases.

- **Try 1** is the trait for a gate question, the debt and the full gate. Most of the code of day 18
  is shared and not copied.
- **Try 2** adds tests of the whole command. The reviewers found no wrong answer in it. But a comment
  of the trait said that an unclear file gives a no, when it gives no answer. And the trait did not
  say what a gate question must refuse in its own folder. The help also promised a check of debts in
  a build that has none.
- **Try 3** repairs all of that. It also gives each wrong folder name of a gate question a message of
  its own.

The judge ran these checks on try 3.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 19 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 3203 pass. 157 of them run only on Linux. |
| `sha256sum`, `ssh-keygen` and the calendar of Python, on 912 random repositories | Ubuntu 24.04 | The same answer each time |
| How often chips opens each file | Ubuntu 24.04 | One time each |
| The memory for a build of 1 GiB | Ubuntu 24.04 | 18 MiB |
| Files and folders with no permission, links, pipes, a full disk, no network | Ubuntu 24.04, not as root | All right |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**What we know and left.** What is owed can have a wrong character. Then the message is the same as
for a line with another name, as on day 18. It is true and has the number of the line, but it does
not say which character is wrong.

**What nobody tested.** That chips never asks the clock is checked only in the code, and not with a
tool. No case can show a build with no gate question, or with two. Only the unit tests and one
reviewer looked at these. No person has read the code yet.

## The receipts of this day

Ten receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips), one
for each requirement. The build of day 18 wrote the receipts for the build of try 3, made with
`cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
