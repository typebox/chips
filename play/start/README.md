# Build chips yourself

chips ties a promise, its test and a program together, and tells you when one of them changes. Here
you write chips yourself, one day at a time. Each day adds one part to it, and has a puzzle and
cases. The cases say when the day is solved. The branch `start` has the puzzles and the cases, and
only the code of day 0.

**Do you want to code now?** Do the commands of [Start on your own
computer](#start-on-your-own-computer). Then open [day 0, step by
step](../../days/00-the-empty-tool/GUIDE.md), which takes five minutes, and [day 1, step by
step](../../days/01-the-fingerprint-of-a-file/GUIDE.md). They tell you which file to open, what to
write and what you see. The later days have no such guide yet.

New here? [The introduction](../../docs/introduction.md) says what chips is for.

## What you need

- Git, and a [Rust toolchain](https://rustup.rs). You need Rust to run the cases, also when you
  write chips in another language. Do you have Rust already? Run `rustup update` first.
- For the checks by hand: `sha256sum`, and from day 4 on Python with PyYAML. No case needs them. On
  Windows, use Git Bash for these checks. [How to check by
  hand](../../days/README.md#check-your-program-by-hand) has the steps.
- `ssh-keygen` from day 3 on, if you want to sign a file yourself. The cases do not need it. It
  comes with Git for Windows, macOS and most kinds of Linux.
- For a proof, Linux or macOS with Kani. No case needs a proof, so you can leave the proofs out.

## Start on your own computer

You need no account for this. chips has no public address yet. So in place of `ADDRESS`, write the
folder of the repository on your computer:

```sh
git clone --single-branch --branch start ADDRESS chips-play
cd chips-play
```

Then test day 0. It is good from the start:

```powershell
$env:CHIPS_DAY = 0; cargo test -p chips --test days
```

That is for PowerShell. In each other shell:

```sh
CHIPS_DAY=0 cargo test -p chips --test days
```

## Solve a day without a guide

1. Read the puzzle of [day 1](../../days/01-the-fingerprint-of-a-file/README.md). Its last part has
   links to the requirements. When the puzzle is not clear, the requirement is right.
2. Write the code in `crates/`. [The architecture](../../docs/architecture.md) says where each part
   goes.
3. Run the cases of the day: the same command, with `CHIPS_DAY` set to 1. It names each case that
   fails, and why. [How a case works](../../days/README.md) explains the files.
4. Compare your program with the tool that the puzzle names, such as `sha256sum`. Some things have
   no case, and the puzzle says which ones. So check them yourself.
5. Commit. Then go on with the next day.

Without `CHIPS_DAY`, the cases of all days run. Then the days that you did not solve yet fail. In
PowerShell, `$env:CHIPS_DAY = $null` takes the number away again.

**Do you want no hints?** Then read `BUILD.md` in the folder of a day only after you solve that day.
It tells how the build of the AI model went. A `GUIDE.md` has answers too, but on the website they
stay closed until you open them. The branch `main` has the full answers.

## Another language

A build in any language can pass the cases. Set `CHIPS_BIN` to the full path of your program, and
run the same command. For the pipeline of a fork, write a file `build.sh` that makes your program
and puts it at `./chips`.

## Let your fork keep the score

A fork is your own copy of the repository on GitHub. Its pipeline runs the cases after each push.
You can do this when chips has a public address.

1. Fork the repository on GitHub. Take away the tick at "Copy the `main` branch only", because you
   need the branch `start`.
2. Open **Actions** in your fork, and turn the pipelines on.
3. Clone your fork. Its address goes in place of `ADDRESS`.
4. Push one change to the branch `start`. The pipeline runs one job for each day, and "Day 0" is
   green. The jobs of the other days are red until you solve them. So GitHub shows the full pipeline
   as failed, and that is normal.
5. Type `YOUR-NAME/chips` on the front page of the website. It shows the days that your pipeline
   passed. Your fork must be public.

When you push the code of a day and its job is green, the website opens the next day.

## The website

The website shows the days as missions. The branch `main` has the program that makes it, and your
copy has only the branch `start`. So make a second copy. It has the answers too:

```sh
git clone --single-branch --branch main ADDRESS chips-main
cd chips-main
cargo run --manifest-path site/Cargo.toml
```

Then open `target/site/index.html` in a browser. Without a fork, press the button on the page of a
day after you solve it.

## The rules of the game

- Change nothing in `days/` and in `.github/`. They decide if a day is solved. The website compares
  their fingerprints, and a changed day does not count.
- You can still cheat, because it is your copy. The website shows your progress to you, and it is
  not proof for somebody else.

## Get new days

Commit your own work first. Then:

```sh
git pull --no-rebase ADDRESS start
```
