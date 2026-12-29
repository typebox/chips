# The build of day 3

`claude-haiku-5-5` solved day 3 on 2026-12-30, alone in a copy of this repository. This is the build
that is in this repository. [Its record](../../../days/03-is-this-signature-good/BUILD.md) has the
verdict of each judge.

**This folder holds the answer.** If you want to solve day 3, do that first.

- [Each try, with its message](haiku.patch). There were two.
- The first try passed all the cases, but each "no" had the same message. The judge found that when
  it read the code.
- The cost was about 0.62 US dollars at list price.

## What we learned

- A test of the builder made a key in a temporary folder, stopped at a question from `ssh-keygen`,
  and stayed there. A builder must give such a tool no way to ask, and must clean up after itself.
- The puzzle is longer than the one of day 2, and the build cost four times as much.
