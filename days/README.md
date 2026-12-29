# The days

Each folder is one day: a puzzle (`README.md`) and the cases that say when the day is done
(`cases/`). Read them in order. Each day needs only the days before it.

A case tests a build from outside, so a build in any language can pass it.

| File of a case | Meaning |
|---|---|
| `args` | The command line, one argument on each line. Empty for no argument. |
| `line-end` | Optional. A mark, such as `<LF>`. chips gets a `\n` in each place where `args` has this mark. |
| `exit` | The expected exit code. |
| `stdout` | Optional. The exact standard output. |
| `stdout-has`, `stderr-has` | Optional. Each line must be somewhere in that output. |
| `proves` | The requirements that the case shows, one id on each line. |
| `files/` | Optional. chips runs in a new folder that holds a copy of these files. |

Some days have a proof too. `PROOF.md` in the folder of the day says what it proves, and `proof/`
holds it. It is for the build in this repository. Another build needs only the cases.

Run all the cases against the build in this repository:

```sh
cargo test -p chips --test days
```

To test your own build, set `CHIPS_BIN` to its full path and run the same command.
