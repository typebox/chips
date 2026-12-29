# Who wrote the code of day 4

| | |
|---|---|
| Puzzle, cases, documents and proof | `claude-opus-5-6`. PyYAML agreed with each case that ends with 0. |
| Review of the puzzle before the build | `claude-sonnet-5-6` |
| Code | `claude-haiku-5-5`, in one round |
| Changes to the code by somebody else | None |

**Before the build, 2026-12-30.** The review found 15 points. The most useful ones were wrong
programs that passed all the cases, such as one that took a title in quotes. So the puzzle got 26 new
cases. One of the proofs did not look at the full name `title`, and now it does. Nobody changed the
puzzle, a case or the proof after the build started.

**The build, 2026-12-30.** Haiku needed 2 tries. The first one passed all the cases, but the format
of two lines was wrong. The second try changed only those lines.

Haiku did not have Kani or PyYAML. The judge ran these checks after the builder stopped. In the first
run, the random test of the judge refused the messages of this build, because it looked for the word
`chips:` before the name of the file. No requirement asks for that word, so the judge corrected the
test and ran it again.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 4 | Rust 1.100.1, on Windows x86_64 and on Ubuntu 24.04 x86_64 | All 197 pass |
| PyYAML, on 9944 random headers that chips accepted | PyYAML 6.0.1, Ubuntu | It found the same id and the same title each time |
| A second reader in Python, on all 35883 random documents | Written by `claude-opus-5-6` from the requirements | The two agree each time, also on the number of the wrong line |
| The proof: `lines`, `ids` and `header_lines` | Kani 0.69.0, Ubuntu | All 3 pass |
| The proof, with a mistake planted in this code | Kani 0.69.0, Ubuntu | It fails for each of 6 mistakes, as it must |
| A file of exactly 1 MiB, and one with 1 byte more | Ubuntu | The first one has an answer. The second one ends with 3. |
| Pipes, devices and links | A pipe and `/dev/zero` on Ubuntu, `NUL` and `CON` on Windows | All end with 3. A link to a file works. |
| The requirements of this repository | Windows | chips reads all 35 |
| The reason in a refusal | `claude-opus-5-6` read the code | Each reason fits |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |
