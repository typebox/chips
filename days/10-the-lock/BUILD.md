# Who wrote the code of day 10

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | Two times `claude-sonnet-5-6`: a critic, and a player who solved the day |
| Code | `claude-haiku-5-5`, in two rounds |
| Changes to the code by somebody else | None |

**Before the build, 2026-12-31.** The critic tried 55 wrong programs, and many of them passed the
first 91 cases. The puzzle got 20 more cases. The critic also saw that no case looked at empty
folders, so the runner now does that for each day. The player tried the advice for Git. It could
make one receipt from the lines of two, and chips accepted that receipt. The advice is a different
one now. Nobody changed the puzzle or a case between the start and the end of the build.

**The build, 2026-12-31.** Haiku needed 4 tries. Try 1 passed all the cases. Haiku then read its own
code again and made it better in tries 2 and 3. The judge found two errors in try 3 that no case
shows:

- When somebody stopped chips in a container, a file stayed in the lock. After that, each save for
  the same requirement failed, until a person deleted the file.
- When the disk was full and there was no lock yet, chips ended with 3 but left an empty folder
  `chips.lock`. The solution of the judge had the same error.

Haiku repaired both in try 4. The judge ran these checks on try 4, after the builder stopped.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 10 | Rust 1.100.1, on Windows x86_64 and on Ubuntu 24.04 x86_64 | All 926 pass |
| A model in Python, on 8465 random saves | Ubuntu, as root and as another user | The same answer and the same files each time. The locks have links, unclear names and errors. |
| A stop in the middle, 429 times | Ubuntu | The file has the full old receipt or the full new one, and the next save works |
| A stop in a container, where each program has the same number | Ubuntu, 4 times | The next save works |
| 40 saves at the same time, for 40 requirements | Ubuntu | The lock has all 40 |
| A write that fails, as on a full disk | Ubuntu, with a limit on the size of a file | chips ends with 3 and changes nothing |
| A lock that chips cannot read or write | Ubuntu, as a user who is not root | chips ends with 3 and names the path |
| A junction as the lock, and one in the lock | Windows 11 | chips refuses each one and names its path |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

Nobody tested a real full disk, a computer that loses its power, or a symbolic link on Windows. For
these, the judge read the code.

## The lock of chips

From this day, this repository has a lock of its own. `chips save` put the receipts of days 9 and 10
in the folder `chips.lock`, one for each requirement that has a case.

- The build of day 9 wrote the receipts of day 10. So no build writes a receipt about itself.
- The verdict comes from `cargo test`, which ran the cases.
- The build is the one of try 4, made with `cargo build --release` on Ubuntu 24.04 x86_64. Your own
  build has another fingerprint, because its folder and its computer are not the same.
- Two requirements of this day have no case, so they have no receipt: links, and a stop in the
  middle.
- **Nobody signed them yet.** A receipt with no signature says what a tool found. It does not say
  that a person stands behind it.
