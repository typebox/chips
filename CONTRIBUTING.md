# Contributing

- One day for each change, in order. Day N+1 starts after day N is merged.
- A day fits on one page. If it does not, it is two days.
- A day holds the puzzle, its cases, and the code. Write the puzzle in plain words. Do not use a
  chips word before the day that explains it.
- Write the code for the day, as small as the day allows.
- When a day shows that the plan is wrong, stop and change `docs/plan.md` first.

Before you open a change:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
