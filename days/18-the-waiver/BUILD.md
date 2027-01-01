# Who wrote the code of day 18

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | Two times `claude-sonnet-5-6`: a critic, and a player who solved the day |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | Two times `claude-opus-5-6`, which did not know what the judge had found |
| Changes to the code by somebody else | None |

**Before the build.** The player solved all the cases at the first run. But one command of the
puzzle used a key that no day makes. The critic found that we used "day" for two things: a step of
this repository, and a date. Now it is only the first one. The critic also found limits that no
sentence gave, such as those of the reason. All of this is corrected. We wrote 68 wrong programs on
purpose, and the cases catch all of them.

**The build, 2027-01-01.** Haiku made 2 tries, and each one passed all the cases.

- **Try 1** is the command. The reviewers found no wrong answer in it. But one message said "the
  reason is empty" when the reason had a wrong character at another place. Large parts of the first
  gate were there two times. And the code said "judge" for what chips does, because our puzzle did.
  The puzzle is corrected too.
- **Try 2** repairs all of that. The two gates now share the code that compares a receipt, reads the
  build and the signers, and writes the answer.

The judge ran these checks on try 2.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 18 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 3014 pass. 142 of them run only on Linux. |
| `sha256sum`, `ssh-keygen` and the calendar of Python, on 979 random repositories | Ubuntu 24.04 | The same answer each time |
| How often chips opens each file | Ubuntu 24.04 | One time each |
| The memory for a build of 1 GiB | Ubuntu 24.04 | 18 MiB |
| Files and folders with no permission, links, pipes, a full disk, no network | Ubuntu 24.04, not as root | All right |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**What we know and left.** A reason with a wrong character gets the same message as a line with
another name. The message is true and has the number of the line, but it does not say which
character is wrong.

**What nobody tested.** That chips never asks the clock is checked only in the code, and not with a
tool. No person has read the code yet.

## The receipts of this day

Eleven receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips),
one for each requirement. The build of day 17 wrote the receipts for the build of try 2, made with
`cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
