# Who wrote the code of day 7

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6`. `ssh-keygen` agreed with each case that ends with 0 or 1. |
| Review of the puzzle before the build | `claude-sonnet-5-6` |
| Code | `claude-haiku-5-5`, in one round |
| Changes to the code by somebody else | None |

**Before the build, 2026-12-30.** The review found six kinds of wrong program that passed all the
cases. One of them accepted a signature for `git` or `file` as a signature on a receipt. The puzzle
got 26 new cases. The review also found a promise that was too large: chips keeps the bytes the
same, but some characters can still mislead the eye. Nobody changed the puzzle or a case between the
start and the end of the build.

**The build, 2026-12-30.** Haiku needed 3 tries. The first one did not compile. Haiku did not commit
the second one, and it says so in the message of the third. Only the case `words-in-another-order`
failed there.

**That case asked for too much.** Two files are wrong in it. The puzzle says that the message names
at least one of them, and the case wanted one exact file. So the second try was perhaps right. Haiku
reported it, and a later commit corrects the case.

One message of this build says "after the sixth line" also for a receipt, which has seven lines. The
number of the line in the message is right.

The judge ran these checks after the builder stopped.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 7 | Rust 1.100.1, on Windows x86_64 and on Ubuntu 24.04 x86_64 | All 582 pass |
| `ssh-keygen -Y verify`, on 3116 random receipts and signatures | OpenSSH 9.6p1, Ubuntu | chips never said yes when `ssh-keygen` said no, and it named the same person each time |
| A second program in Python, on the form of these receipts | Written by `claude-opus-5-6` from the requirements | The two agree each time, also on the number of the wrong line |
| How often chips opens the receipt | The messages of Linux about opened files | One time. The same check finds two in a program that looks two times. |
| The largest receipt, and one byte more | Ubuntu | The first is good, and the second has no answer |
| A file of 1 GiB as the receipt | Ubuntu | It ends with 3, and the most memory in all checks was 20 MiB |
| Pipes, devices, links and a full disk | Ubuntu, and `NUL` and `CON` on Windows | All end with 3. A link to a file works. |
| No private key | `claude-opus-5-6` read the code | chips asks for none and reads none |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |
