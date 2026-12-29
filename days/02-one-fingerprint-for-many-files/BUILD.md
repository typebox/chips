# Who wrote the code of day 2

| | |
|---|---|
| Puzzle, cases, documents and proof | `claude-opus-5-6`. The expected fingerprints come from `sha256sum`. |
| Review of the puzzle before the build | `claude-sonnet-5-6` |
| Code | `claude-haiku-5-5`, in one round |
| Changes to the code by somebody else | None |

**Before the build, 2026-12-30.** The review found 11 points. One was an error in the proof, which
refused a correct program. Three more were wrong programs that passed all the cases. The puzzle
got four new cases. Later its words became simpler and it got links to its documents. Nobody changed
the puzzle, a case or the proof after the build started.

**The build, 2026-12-30.** Haiku needed 2 tries. In the first one all the cases passed, but the
format of one line of code was wrong. The second try changed only that line.

Haiku did not have Kani, so it never saw the answer of the proof tool. The judge ran these checks
after the builder stopped.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0, 1 and 2 | Rust 1.100.1, on Windows x86_64 and on Ubuntu 24.04 x86_64 | All 38 pass |
| The proof: `short`, `refused_names` and `full` | Kani 0.69.0, Ubuntu | All 3 pass. `full` took 52 seconds. |
| The proof, with a mistake planted in this code | Kani 0.69.0, Ubuntu | It fails for each of 5 mistakes, as it must |
| `sha256sum` on 40 random lists that the builder never saw | GNU coreutils 8.32 on Windows, 9.4 on Ubuntu | All 40 agree on each system |
| Names with a line end, and a name that is not UTF-8 | Windows and Ubuntu. The name that is not UTF-8 on Ubuntu only. | All end with 2 |
| A pipe, `/dev/zero`, a folder and a broken link in the list | Ubuntu | All end with 3. A link to a file works. |
| A file of 1 GiB in the list, with less than 64 MiB of memory | Ubuntu | Pass: 2.2 MiB |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |
