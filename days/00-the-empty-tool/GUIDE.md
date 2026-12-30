# Day 0, step by step

The code of day 0 is there already. In five minutes you see how a day works: run the program, break
it, and repair it.

## Before you start

You need Git and Rust on your computer. Ask for their versions:

```powershell
git --version
cargo --version
```

If one of them does not answer, install [Git](https://git-scm.com) or [Rust](https://rustup.rs), and
open a new window. Did you install Rust some time ago? Then run `rustup update` first.

**Do you have the folder `chips-play` already?** Then go into it, and go on with [step
1](#1-run-the-program):

```powershell
cd chips-play
```

If not, make your copy. You work in a fork: your own copy of chips on GitHub. After each push it runs
the cases, and it says which days you solved.

1. Open [the fork page of chips](https://github.com/typebox/chips/fork) and sign in. Take away the
   tick at "Copy the `main` branch only", because you need the branch `start`. Press "Create fork".
2. Type this command. It asks for the address of your fork. Copy it from your browser now, while you
   see the first page of the fork. It looks like `https://github.com/ana/chips`.

```powershell
$fork = Read-Host "The address of your fork"
```

3. Open **Actions** in your fork, and press the button that turns the pipelines on.

Now get the files:

```powershell
git clone --single-branch --branch start $fork chips-play
cd chips-play
```

Do you want no GitHub account? Then use this in place of the steps above. You can add a fork later:

```powershell
git clone --single-branch --branch start https://github.com/typebox/chips.git chips-play
cd chips-play
```

**All commands of the guides run in this folder.** They are for PowerShell. On Linux, on a Mac and
in Git Bash, only these are different:

| In PowerShell | In another shell |
|---|---|
| `$env:CHIPS_DAY = 0` | `export CHIPS_DAY=0` |
| `$LASTEXITCODE` | `echo $?` |
| `$fork = Read-Host "The address of your fork"` | `read -r fork` |

## 1. Run the program

```powershell
cargo run -q -p chips -- nonsense
$LASTEXITCODE
```

**You see:** `chips: this build has no command 'nonsense'. See 'chips --help'.` and then `2`. That
number is the exit code. A script reads it, and 2 means that the command line is wrong.

## 2. Run the cases

```powershell
$env:CHIPS_DAY = 0
cargo test -p chips --test days
```

**You see:** `test result: ok`. The three cases of this day are green. Cargo says `1 passed`,
because one test of Cargo runs all the cases.

## 3. Break it

Open `crates/chips-plugin/src/lib.rs`. Look for the text `this build has no command`. It is in the
function `run`. Take away the two `'` around `{}`, so that the line is:

```rust
        "chips: this build has no command {}. See 'chips --help'.",
```

Save the file, and run the cases again:

```powershell
cargo test -p chips --test days
```

**You see:** `FAILED`, and this line:

```text
00-the-empty-tool\cases\unknown-command: stderr-has: "'nonsense'" is not in "chips: this build has no command nonsense. See 'chips --help'.\n"
```

Read it from left to right: the case, the rule that is broken, what the case wants, and what your
program wrote. Each red case tells you this. Now open the folder of the case,
`days/00-the-empty-tool/cases/unknown-command`. Its files are small, and they say the same.

## 4. Repair it

Put the two `'` back, and run the cases again. They are green.

That is how each day works: run the cases, read the first red one, change the code, and run them
again.

## 5. Finish day 0

You finish a day with a push to your fork. First ask where your copy sends a push:

```powershell
git remote -v
```

**You see:** the address of your fork, two times. Is it another address? Then your copy is not from a
fork, so do not push yet:

- Do you want a fork? Do the steps 1 to 3 of [Before you start](#before-you-start). Then connect your
  copy to it:

```powershell
git remote set-url origin $fork
git pull --no-rebase --no-edit origin start
```

- Do you want no fork? Then you are ready here. On the website, open [the page of day
  0](README.md#cases). Press "I play without a fork", and mark the day yourself.

Each commit shows your name and your address to everybody. GitHub has a private address for you, in
Settings, at "Emails". Is this your first commit on this computer? Then tell Git who you are, with
your own name and address:

```powershell
git config --global user.name "Ana"
git config --global user.email "ana@example.com"
```

Your files are the same as at the start, so the commit of this day is empty:

```powershell
git commit --allow-empty -m "Day 0: I know the way"
```

Now push it. The first time, Git can ask you to sign in to GitHub:

```powershell
git push
```

**You see:** in your fork, at **Actions**, a new pipeline. When it is finished, the job "Day 0" is
green. The other days are red until you solve them. So GitHub shows the full pipeline as failed, and
that is normal.

Now open the website, and give the name of your fork at "Play in your fork". It reads the pipeline,
and opens day 1. Do you have no website yet? The page **Actions** says the same. The file `README.md`
in `chips-play` says how to make the website.

**Go on with [day 1](../01-the-fingerprint-of-a-file/GUIDE.md).** There you write the code yourself.
