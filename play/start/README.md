# Build chips yourself

chips shows why you can trust a build. Here you make it, one day at a time. Each day has a puzzle,
and cases that say when you are done. This branch has the puzzles and the cases, and only the code
of day 0. It has no answers.

New here? [The introduction](docs/introduction.md) says what chips is for.

## Start

1. Fork the repository on GitHub. Take away the tick at "Copy the `main` branch only", because
   `main` has the answers and this branch does not.
2. Open **Actions** in your fork, and turn the pipelines on.
3. Get only this branch:

   ```sh
   git clone --single-branch --branch start https://github.com/YOUR-NAME/chips.git
   ```

4. Push one change to the branch `start`. The pipeline runs one job for each day, and "Day 0" is
   green.
5. Type `YOUR-NAME/chips` on the website. It shows the days that your pipeline passed. Your fork
   must be public.

## Solve a day

Read the puzzle of [day 1](days/01-the-fingerprint-of-a-file/README.md) and write the code in
`crates/`. Then run its cases:

```sh
CHIPS_DAY=1 cargo test -p chips --test days
```

In PowerShell, set the number first with `$env:CHIPS_DAY = 1`. Without a number, the cases of all
days run.

Commit and push. When the job "Day 1" is green, the day is solved, and the website opens the next
one.

**Another language?** Write a file `build.sh` that makes your program and puts it at `./chips`. The
pipeline then tests that program.

## The rules of the game

- Change nothing in `days/` and in `.github/`. They are the judge. The website compares their
  fingerprints, and a changed day does not count.
- You can still cheat, because it is your fork. The website shows your progress to you, and it is
  not proof for somebody else.
- [How the code is built](docs/architecture.md) says where each part goes.

## Get new days

Write the address of the original repository in place of `ADDRESS`:

```sh
git pull ADDRESS start
```
