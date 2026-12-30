# Day 0, step by step

The code of day 0 is there already. In five minutes you see how a day works: run the program, break
it, and repair it.

The commands are for PowerShell, in the folder `chips-play`.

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

**You see:** `test result: ok`. The three cases of this day are green.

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

**Go on with [day 1](../01-the-fingerprint-of-a-file/GUIDE.md).** There you write the code yourself.
