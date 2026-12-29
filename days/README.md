# The days

Each folder is one day: a puzzle (`README.md`) and the cases that say when the day is done
(`cases/`). Read them in order. Each day needs only the days before it.

A case tests a built `chips` from outside, so a build in any language can pass it.

| File of a case | Meaning |
|---|---|
| `args` | The command line, one argument on each line. Empty for no argument. |
| `exit` | The expected exit code. |
| `stdout` | Optional. The exact standard output. |
| `stdout-has`, `stderr-has` | Optional. Each line must be somewhere in that output. |
| `files/` | Optional. chips runs in a new folder that holds a copy of these files. |

Run all the cases against the build in this repository:

```sh
cargo test -p chips --test days
```

To test your own build, set `CHIPS_BIN` to its full path and run the same command.
