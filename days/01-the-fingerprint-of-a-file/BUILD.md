# Who built day 1

| | |
|---|---|
| Puzzle and cases | `claude-opus-5-6`. The expected fingerprints come from `sha256sum`. |
| Code | `claude-haiku-5-5`, in three rounds |
| Changes to the code by somebody else | None |

**Round 1, 2026-12-29.** The first build. It needed 2 test runs. The first did not compile: `sha2`
0.11 has no `io::Write` for `Sha256`.

**The puzzle changed on 2026-12-30.** Builds by other models showed what it did not say: the memory
limit, devices and pipes, and `--help`. The code of round 1 met the memory limit. It did not have
`--help`, and it gave a fingerprint for the Windows device `NUL`.

**Round 2, 2026-12-30.** Haiku changed the command for the new puzzle. All the tests passed on the
first run after the change.

**Round 3, 2026-12-30.** The architecture got a new rule: the core turns off the parts of a
dependency that it does not use. Haiku did that for `sha2`, and the crate `const-oid` left the build.
All the tests passed on the first run after the change.

The puzzle and the cases were fixed before each round. The builder reported the number of test runs.
The checks below were run on the code of round 3, after the builder stopped, and not by the builder.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 and 1 | Rust 1.100.1, on Windows x86_64 and on Ubuntu 24.04 x86_64 | All 14 pass. No case changed during a round. |
| `sha256sum` on 17 files that the builder never saw, 0 bytes to 50 MiB | GNU coreutils 8.32, Windows | All 17 agree |
| A file of 1 GiB, with less than 64 MiB of memory used | Windows peak working set | Pass: 3.8 MiB, and `sha256sum` agrees |
| Devices and pipes, with a limit of 5 seconds | `NUL` and `CON` on Windows; a named pipe, `/dev/zero`, `/dev/null` and `/dev/stdin` on Ubuntu | All end with 3 |
| Links | Ubuntu | A link to a file gives its fingerprint. A link to a folder and a broken link end with 3. |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |
