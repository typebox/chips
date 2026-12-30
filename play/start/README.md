# Build chips yourself

chips ties a promise, its test and a program together, and tells you when one of them changes. Here
you write chips yourself, one day at a time. Each day adds one part to it, and has a puzzle and
cases. The cases say when the day is solved. The branch `start` has the puzzles and the cases, and
only the code of day 0.

**Do you want to code now?** Open [day 0, step by step](../../days/00-the-empty-tool/GUIDE.md). It
starts with your own copy, and the coding takes five minutes. Then do [day 1, step by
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

## Start in your fork

A fork is your own copy of the repository on GitHub. Its pipeline runs the cases after each push, so
it keeps the score. A commit alone does not solve a day: the job of that day must be green.

1. [Fork chips on GitHub](https://github.com/typebox/chips/fork). Take away the tick at "Copy the
   `main` branch only", because you need the branch `start`. Your fork must be public.
2. Open **Actions** in your fork, and turn the pipelines on.
3. Get the files. Write your name on GitHub in place of `YOUR-NAME`:

```sh
git clone --single-branch --branch start https://github.com/YOUR-NAME/chips.git chips-play
cd chips-play
```

4. Commit and push after each day. The pipeline has one job for each day. The jobs of the days that
   you did not solve yet are red. So GitHub shows the full pipeline as failed, and that is normal.
5. Give the name of your fork on the front page of [the website](#the-website). When the job of a day
   is green, the website opens the next day.

Each commit shows your name and your address to everybody. GitHub has a private address for you, in
Settings, at "Emails".

## Or start without a fork

You need no account for this. Nobody runs the cases for you, so you mark the days yourself:

```sh
git clone --single-branch --branch start https://github.com/typebox/chips.git chips-play
cd chips-play
```

Do you want a fork later? Do the steps 1 and 2, and connect your copy to it. The last commit is
empty, because a push with nothing new starts no pipeline:

```sh
git remote set-url origin https://github.com/YOUR-NAME/chips.git
git pull --no-rebase --no-edit origin start
git commit --allow-empty -m "Start my fork"
git push
```

## Test your copy

Day 0 is good from the start:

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
5. Commit and push. When the job of the day is green, go on with the next day.

Without `CHIPS_DAY`, the cases of all days run. Then the days that you did not solve yet fail. In
PowerShell, `$env:CHIPS_DAY = $null` takes the number away again.

**Do you want no hints?** Then read `BUILD.md` in the folder of a day only after you solve that day.
It tells how the build of the AI model went. A `GUIDE.md` has answers too, but on the website they
stay closed until you open them. The branch `main` has the full answers.

## Another language

A build in any language can pass the cases. Set `CHIPS_BIN` to the full path of your program, and
run the same command. For the pipeline of a fork, write a file `build.sh` that makes your program
and puts it at `./chips`.

## The website

The website shows the days as missions. The branch `main` has the program that makes it, and your
copy has only the branch `start`. So make a second copy, next to `chips-play` and not in it. It has
the answers too. Do this in a new window, in the folder that has `chips-play`:

```sh
git clone --single-branch --branch main https://github.com/typebox/chips.git chips-main
cd chips-main
cargo run --manifest-path site/Cargo.toml
```

Then open `target/site/index.html` in a browser, and give the name of your fork. Without a fork,
press "I play without a fork" on the page of a day. Then you can mark that day.

## The rules of the game

- Change nothing in `days/` and in `.github/`. They decide if a day is solved. The website compares
  their fingerprints, and a changed day does not count.
- You can still cheat, because it is your copy. The website shows your progress to you, and it is
  not proof for somebody else.

## Get new days

Commit your own work first. Then, in `chips-play`:

```sh
git pull --no-rebase --no-edit https://github.com/typebox/chips.git start
```

Do you have the website? Make it again too, in `chips-main`. An old website does not know the new
days, so it does not count them:

```sh
git pull
cargo run --manifest-path site/Cargo.toml
```
