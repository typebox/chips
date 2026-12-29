# chips

chips shows why you can trust a build. For each requirement it keeps a signed record: this tool,
at this version, said "pass", for this requirement, on this build.

chips is never the judge. A test runner or a proof tool gives the verdict. chips files it, ties it
to the exact bytes, and tells you when something changed after.

**State:** day 1. The tool can fingerprint a file, and nothing more. Do not use it for real work.

## Built one day at a time

This repository is also the tutorial of how chips works. Each day has a puzzle, the cases that say
when it is solved, and code that passes them. Start at [day 0](days/00-the-empty-tool/README.md).
The [plan](docs/plan.md) lists the days to come.

A small AI model writes the code from the puzzle and the cases, and an outside tool judges it.
Each day says [who built it](days/01-the-fingerprint-of-a-file/BUILD.md) and what the judge said.

## A small core, and plugins

- `chips-core` is the part that you must trust. It is small enough to read in full.
- Each other feature is a plugin: a crate that you put in your build, or leave out.
- You build chips yourself, so you choose what is in it.

[The architecture](docs/architecture.md) shows how to write a plugin and how to make your own
build.

## Build and test

You need a [Rust toolchain](https://rustup.rs).

```sh
cargo build --release
cargo test
```

## Licence

Not chosen yet. Until this repository has a licence file, nobody has permission to use, copy or
change the code.
