# chips

chips shows why you can trust a program. It ties a promise, its test and the exact program together,
and tells you when one of them changes. For each requirement it keeps a signed record: this tool, at
this version, said "pass", for this requirement, on this build.

chips is never the judge. A test runner or a proof tool gives the verdict. chips files it, ties it
to the exact bytes, and tells you when something changed after.

**New here?** Read [the introduction](docs/introduction.md): the idea of chips on one page, and how
its documents work together.

**State:** day 20. The tool can take the fingerprint of a file and of a list of files, and check a
signature. It can read one requirement, write one item of evidence, and write a receipt. It also
says who signed a receipt, and if the receipt is still true for the files of today. It finds each
requirement of a repository with the tests that show it, and takes their verdicts from the report of
a test tool. It keeps the receipts in a lock, and the gate says yes only when each requirement has a
signed receipt that is still true. It also names each word that the dictionary does not want, and
finds the tests in Rust, C# and Python that show a requirement. A second gate also takes a signed
waiver with a last date. The full gate also says no when a debt is past its due date. When a team
uses approvals, it also says no when a person did not say yes to the text of today. It can do
nothing more. Do not use it for real work.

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

## Licence

[Apache-2.0](LICENSE), for the code, the cases and the documents. You can use, change and sell them.
Keep the licence with them, and say what you changed.
