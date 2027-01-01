# Build chips yourself

chips ties a promise, the result of its test and a program together, and tells you when the promise
or the program changes. Here you write chips yourself, one day at a time. Each day adds one part to
it, and has a puzzle and cases. The cases say when the day is solved. This repository has the
puzzles and the cases, and only the code of day 0.

**Do you want to code now?** Open [day 0, step by step](../../days/00-the-empty-tool/GUIDE.md). It
starts with your own copy, and the coding takes five minutes. Then do [day 1, step by
step](../../days/01-the-fingerprint-of-a-file/GUIDE.md). They tell you which file to open, what to
write and what you see. The later days have no such guide yet.

[The website](https://typebox.github.io/chips/) shows the days as missions, and it shows how far you
are.

New here? [The introduction](../../docs/introduction.md) says what chips is for.

## What you need

- Nothing but a browser and an account on GitHub, when you [code in the
  browser](#code-in-the-browser). The points below are for your own computer.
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

1. [Fork chips-play on GitHub](https://github.com/typebox/chips-play/fork). Your fork must be
   public.
2. Open **Actions** in your fork, and turn the pipelines on.
3. Get the files. Write your name on GitHub in place of `YOUR-NAME`:

```sh
git clone https://github.com/YOUR-NAME/chips-play.git chips-play
cd chips-play
```

4. Commit and push after each day. The pipeline has one job for each day that you solved, and it
   says which day is next. It is red only when something broke, such as the build or an earlier day.
   A day that you solved keeps its job, also when it is the last one. So you see it when a later
   change breaks that day, or when an update brings a new case that your program does not pass.
5. Give the name of your fork on the page [How to
   play](https://typebox.github.io/chips/how-to-play.html#in-your-fork) of the website. When the job
   of a day is green, the website opens the next day.

Each commit shows your name and your address to everybody. GitHub has a private address for you, in
Settings, at "Emails".

## Code in the browser

GitHub Codespaces gives you an editor and a terminal in the browser, and Rust is there already. So
you can leave out step 3 above.

1. In your fork, press **Code**, then **Codespaces**, and then "Create codespace on main".
2. Use the commands for "each other shell", because the terminal is not PowerShell.
3. Commit and push in the same way. The codespace knows who you are.
4. Stop the codespace when you finish. The time counts on your own account, and [GitHub says how
   much is free](https://docs.github.com/en/billing/concepts/product-billing/github-codespaces).

## Or start without a fork

You need no account for this. Nobody runs the cases for you, so you mark the days yourself on the
website, on the page of each day:

```sh
git clone https://github.com/typebox/chips-play.git chips-play
cd chips-play
```

Do you want a fork later? Do the steps 1 and 2, and connect your copy to it. The last commit is
empty, because a push with nothing new starts no pipeline:

```sh
git remote set-url origin https://github.com/YOUR-NAME/chips-play.git
git pull --no-rebase --no-edit origin main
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
stay closed until you open them. The repository [chips](https://github.com/typebox/chips) has the
full answers.

## Another language

A build in any language can pass the cases. Set `CHIPS_BIN` to the full path of your program, and
run the same command. For the pipeline of a fork, write a file `build.sh` that makes your program
and puts it at `./chips`.

## The rules of the game

- Change nothing in `days/` and in `.github/`. They decide if a day is solved. The website compares
  their fingerprints, and a changed day does not count.
- You can still cheat, because it is your copy. The website shows your progress to you, and it is
  not proof for somebody else.

## Get new days

Commit your own work first. Then, in `chips-play`:

```sh
git pull --no-rebase --no-edit https://github.com/typebox/chips-play.git main
```

## Licence

[Apache-2.0](https://github.com/typebox/chips/blob/main/LICENSE), as for chips itself. You can use,
change and sell the code. Keep the licence with it, and say what you changed.
