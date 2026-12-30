# Who wrote the code of day 6

| | |
|---|---|
| Puzzle, cases, documents and proof | `claude-opus-5-6`. `sha256sum`, PyYAML and `tail` with `cmp` agreed with the receipts of the cases. |
| Review of the puzzle before the build | `claude-sonnet-5-6` |
| Code | `claude-haiku-5-5`, in one round |
| Changes to the code by somebody else | None |

**Before the build, 2026-12-30.** The review found eight kinds of wrong program that passed all the
cases. One of them compared only the first letter of the name of a line, and the proof did not see
it either, because its name had one letter. So the name in the proof now has two letters, and the
puzzle got 14 new cases. The review also found a sentence in `PROOF.md` that allowed what the proof
refuses. Nobody changed the puzzle, a case or the proof after the build started.

**The build, 2026-12-30.** Haiku needed 1 try. It reads each of the six lines with the function that
has the proof, and it checks each line before it goes on to the next one. In one place it wrote a
step again that `fingerprint_of` in `hash.rs` does already. The result is the same, so the code
stays as it is.

Haiku did not have Kani or PyYAML. The judge ran these checks after the builder stopped.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 6 | Rust 1.100.1, on Windows x86_64 and on Ubuntu 24.04 x86_64 | All 451 pass |
| A second program in Python, on 22880 random sets of three files | Written by `claude-opus-5-6` from the requirements | The two agree each time, also on the number of the wrong line |
| PyYAML, on the 7217 receipts of these sets | PyYAML 6.0.1, Ubuntu | It found the same values each time |
| The proof: `read_then_write` and `write_then_read` | Kani 0.69.0, Ubuntu | Both pass |
| The proof, with a mistake planted in this code | Kani 0.69.0, Ubuntu | It fails for each of 8 mistakes, as it must |
| A build of 1 GiB | Ubuntu | It has a receipt, with 20 MiB of memory |
| Pipes, devices and links | Pipes and `/dev/zero` on Ubuntu, `NUL` and `CON` on Windows | All end with 3. A link to a file works. |
| A receipt for chips itself | Windows, `tail` and `cmp` | Without its first line it is the evidence again |
| Each of the six lines from the function with the proof | `claude-opus-5-6` read the code | It is so |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |
