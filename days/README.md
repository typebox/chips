# The days

Each folder is one day: a puzzle (`README.md`) and the cases that say when the day is done
(`cases/`). Read them in order. Each day needs only the days before it.

Some days have a `GUIDE.md` too. It leads you through the code step by step.

A case tests a build from outside, so a build in any language can pass it.

| File of a case | Meaning |
|---|---|
| `args` | The command line, one argument on each line. Empty for no argument. |
| `line-end` | Optional. A mark, such as `<LF>`. chips gets a `\n` in each place where `args` has this mark. |
| `exit` | The expected exit code. |
| `stdout` | Optional. The exact standard output. A Windows line end counts as `\n`. |
| `stdout-sha256` | Optional. The fingerprint of standard output, with no change to a byte. |
| `stdout-has`, `stderr-has` | Optional. Each line must be somewhere in that output. |
| `stderr-lacks` | Optional. No line of it can be in standard error. |
| `proves` | The requirements that the case shows, one id on each line. |
| `files/` | Optional. chips runs in a new folder that holds a copy of these files. |

Some days have a proof too. `PROOF.md` in the folder of the day says what it proves, and `proof/`
holds it. It is for the build in this repository. Another build needs only the cases.

Run all the cases against the build in this repository:

```sh
cargo test -p chips --test days
```

To run the cases of one day only, set `CHIPS_DAY` to its number. To test your own build, set
`CHIPS_BIN` to its full path. Then run the same command. The program that runs the cases is
`run.rs`. It takes no code from the build that it tests.
