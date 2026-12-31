# Who wrote the code of day 8

| | |
|---|---|
| Puzzle, cases, proof and documents | `claude-opus-5-6`. `sha256sum` and `ssh-keygen` agreed with each case that ends with 0 or 1. |
| Review of the puzzle before the build | `claude-sonnet-5-6` |
| Code | `claude-haiku-5-5`, in one round |
| Changes to the code by somebody else | `claude-opus-5-6` removed repeated code after the build. See below. |

**Before the build, 2026-12-30.** The review found 11 kinds of wrong program that passed all the
cases. One of them accepted a signature on a text that was not exactly the receipt. The puzzle got
17 more cases. Some sentences promised too much, and they say less now. Nobody changed the puzzle,
the proof or a case between the start and the end of the build.

**The build, 2026-12-30.** Haiku needed 1 try. It did not find the program that runs the cases,
although `cargo test` runs it. So it also wrote a small script of its own for them. That script is
not in this repository.

**A change after the build, 2026-12-30.** Two parts of the code of Haiku were there two times, in
`check.rs` and in `verify_receipt.rs`: the function `no_answer`, and the lines that read a receipt,
a signature and a list. `claude-opus-5-6` put them in one place. In the repository chips, the file
`docs/trials/day-08/haiku.patch` has the code before this change.

The program before and the program after gave the same exit code, output and messages in all 259
cases of days 7 and 8. The judge then ran the cases of all days, the three proofs and the random
tests again. All pass, with 3278 more sets of files for this day and 2334 more receipts for day 7.

The judge ran these checks on the build of Haiku, after the builder stopped.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 8 | Rust 1.100.1, on Windows x86_64 and on Ubuntu 24.04 x86_64 | All 710 pass |
| The three proofs of this day | Kani 0.69.0, Ubuntu | Pass |
| `sha256sum` and `ssh-keygen -Y verify`, on 4003 random sets of files | OpenSSH 9.6p1, Ubuntu | chips gave the same answer each time, and it named the same points |
| How often chips opens each of the five files | The messages of Linux about opened files | One time |
| A build of 1 GiB | Ubuntu | A yes and a no are both right, and the most memory was 13 MiB |
| Files with other dates, from 1970 to 2096 | Ubuntu, in the random sets | The dates change nothing. The code asks no clock. |
| Pipes, devices, links and a full disk | Ubuntu | Pipes, devices and the full disk end with 3. A link to a file works. |
| The step from the proof to the command | `claude-opus-5-6` read the code | The command says yes only when `is_current` is true |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**The core is complete with this day.** The plan says that a person reads all of it before day 9
starts. That has not happened yet.
