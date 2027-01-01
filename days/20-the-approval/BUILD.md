# Who wrote the code of day 20

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | `claude-sonnet-5-6`, a player who solved the day. `claude-opus-5-6`, a critic, and then three more reviewers |
| Code | `claude-haiku-5-5`, in three rounds |
| Review of the code | Four times `claude-opus-5-6`, which did not know what the judge had found |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the cases of the day that run on Windows at the first run.
They asked what happens when `chips.approvals` is a link or a file, and a test is unclear too. No
sentence said that. The critic found a hole that the puzzle did not name. In C#, the id of a tag can
be a constant in another file. When somebody exchanges two constants, no approval ends. chips does
not see that, and now the puzzle says so.

Then two reviewers planted errors in the build of the player. Some of these wrong programs passed
all the cases. One of them knew only the name `Chips.approvals` with its first capital. With
`chips.approvalS` it said yes, with no approval. So the day got 34 more cases. We also wrote 39
wrong programs on purpose, and the cases catch all of them.

**The build, 2027-01-01.** Haiku made 3 tries, and each one passed all the cases.

- **Try 1** is the command, the gate question and the larger hook. Each of the four plugins that
  find tests has two parts now.
- **A reviewer found a wrong answer in try 1.** chips made a list of `<folder>` to see if
  `chips.approvals` is there. When only that one reading failed, chips took the folder as missing,
  and the full gate said yes. The reviewer made the error on purpose, and nobody saw it in real use.
  No case can show it.
- **Try 2** repairs that: the lock has one rule for this, and the approvals use it. It also shares
  two pieces of code that were there two times, and a test that could not fail now can.
- **Try 3** corrects two comments of the hook and one more test.

The judge ran these checks on try 3.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 20 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 3420 pass. 179 of them run only on Linux. |
| `sha256sum` and `ssh-keygen`, on 811 random repositories with tests in four languages | Ubuntu 24.04 | The same answer each time |
| How often chips opens each file | Ubuntu 24.04 | One time each |
| The memory for a build of 1 GiB, with no approvals | Ubuntu 24.04 | 18 MiB |
| Files and folders with no permission, a full disk, no network | Ubuntu 24.04, not as root | All right |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

A reviewer also ran the builds of day 19 and of try 2 next to each other, 6110 times, on Windows.
The commands of the older days gave the same answers.

**What we know and left.** An approval counts whole files, so a change near a test can end it too.
It does not see the code behind a test.

**What nobody tested.** That chips never asks the clock is checked only in the code, and not with a
tool. Nobody measured the memory for a repository with very many tests. No person has read the code
yet.

## The receipts of this day

Ten receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips), one
for each requirement. There is also a new receipt for [one requirement of day
19](../../docs/epics/debt/requirements/RQ-full-gate-has-no-answer-for-unclear-files.md), because its
words changed today. The build of day 19 wrote these receipts for the build of try 3, made with
`cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
