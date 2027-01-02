# chips

chips shows who answers for each promise of a program. For each requirement it keeps a signed
record: this tool, at this version, said "pass", for this requirement, on this build. It tells you
when the requirement or the build changes.

chips is never the judge. A test runner or a proof tool gives the verdict, and a person types it.
chips files it, ties it to the exact bytes, and tells you when something changed after.

**Do not use it for real work yet.** A yes means that a person signed for each requirement. It does
not mean that chips saw a test pass. [What a yes does not
say](docs/introduction.md#what-a-yes-does-not-say) has the details. AI models wrote the code, and no
person has read all of it yet. Do you want to be the first? [How to read the code behind a
yes](crates/READING.md) says where to start.

**New here?** Read [the introduction](docs/introduction.md): the idea of chips on one page, and how
its documents work together.

**State:** day 30 of 30. chips can write a receipt, check its signature, and give one yes or no for
a whole repository. It also finds the tests of each requirement, shows what stands behind a yes, and
compares the receipts with the report of a test tool. It names each requirement that is gone since
an older state, and each one that has no test and no file by hand. The gate can ask for that too.
[What is there today](docs/introduction.md#what-is-there-today) has the full list.

On chips itself, the gate says no. Many requirements have no receipt yet, and nobody signed the
others. [Day 26](days/26-the-chain/README.md) says what a yes needs, and nobody did that work yet.

## One day at a time

This repository is also the tutorial of how chips works. Each day adds one part to chips. It has a
puzzle, the cases that say when it is solved, and code that passes them. Start at [day
0](days/00-the-empty-tool/README.md). The [plan](docs/plan.md) lists the days to come.

Do you want to play it? The players have a repository of their own,
[chips-play](https://github.com/typebox/chips-play), with only the code of day 0. [How to
start](play/start/README.md) has the steps. You work in your fork of it, and its pipeline runs the
cases of each day. [The website](https://typebox.github.io/chips/) shows the days as missions, and
it reads your progress from your fork. You can also play without a fork, and mark the days yourself.

A small AI model writes the code from the puzzle and the cases, and an outside tool judges it. Each
day says [who the builder was](days/01-the-fingerprint-of-a-file/BUILD.md) and what the judge said.

## Requirements and decisions

[The requirements and decisions](docs/epics/README.md) are in epics, one for each subject. The
requirements say what is true of each chips, in any language. The decisions say what we chose. The
lenses explain each one to three readers: a person who asks why, an engineer and a business analyst.
[The dictionary](docs/dictionary/README.md) has the words with a special meaning. From day 4 on,
chips learns to read them, and at the end it checks itself with them.

[The concepts](docs/concepts/README.md) are the ideas of computer science behind the days. Each page
has one idea, a small example, and other places where you meet it.

## A small core, and plugins

- `chips-core` is the part that you must trust. It is small enough to read in full.
- The commands of the core, such as `chips hash`, are in the crate `chips`.
- Each other feature is a plugin: a crate that you put in your build, or leave out.
- You make your own build, so you choose what is in it.

[The architecture](docs/architecture.md) shows how to write a plugin and how to make your own build.

## Make a build and test it

You need a [Rust toolchain](https://rustup.rs).

```sh
cargo build --release
cargo test
```

## Report a security hole

A yes that is false is a security hole. [SECURITY.md](SECURITY.md) says how to report one in
private.

## Licence

[Apache-2.0](LICENSE), for the code, the cases and the documents. You can use, change and sell them.
Keep the licence with them, and say what you changed.
