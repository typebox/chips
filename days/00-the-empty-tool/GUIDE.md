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

Do you have the folder `chips-play` already? Then only go into it. If not, make your copy. chips has
no public address yet, so write the folder of the repository on your computer in place of `ADDRESS`:

```powershell
git clone --single-branch --branch start ADDRESS chips-play
cd chips-play
```

**All commands of the guides run in this folder.** They are for PowerShell. On Linux, on a Mac and
in Git Bash, only these are different:

| In PowerShell | In another shell |
|---|---|
| `$env:CHIPS_DAY = 0` | `export CHIPS_DAY=0` |
| `$LASTEXITCODE` | `echo $?` |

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

## 5. Mark day 0 as solved

On the website, open [the page of day 0](README.md#cases). Press the button "My build passes: mark
day 0 as solved". This opens day 1. Does the website follow your fork? Then there is no button, and
a push to your fork does it. Do you have no website yet? Then leave this step out. The file
`README.md` in `chips-play` says how to make the website.

**Go on with [day 1](../01-the-fingerprint-of-a-file/GUIDE.md).** There you write the code yourself.
