# Day 1, step by step

You write a program that prints the **fingerprint** of a file: a short text, made from all the bytes
of the file. Change one byte, and the fingerprint is a different one. So you can see if a file is
still the same.

[The puzzle](README.md) says exactly what the program must do. Read its first part, up to "Check
it". Then do each step here in order. After each step, look if you see the same as the guide.

- **Type or copy** the code that is open. It is only the frame.
- **Write it yourself** where the guide says so. That is the part that you learn from. Below it is
  an answer that you can open.

The commands are for PowerShell, in the folder `chips-play`. [Day 0](../00-the-empty-tool/GUIDE.md)
says how to get it. In another shell, these are different:

| In PowerShell | In another shell |
|---|---|
| `$env:CHIPS_DAY = 1` | `export CHIPS_DAY=1` |
| `$LASTEXITCODE` | `echo $?` |
| The first line of the test in step 5 | `mkdir -p target && printf abc > target/abc.txt` |
| `(Get-FileHash target/abc.txt).Hash.ToLower()` | `sha256sum target/abc.txt` |
| `NUL` in step 7 | `/dev/null` |
| Step 8 | Leave it out |

## The Rust that you need today

You do not need to know Rust. These signs are enough for today:

| Sign | Meaning |
|---|---|
| `let x = ...;` | Makes the variable `x`. With `let mut`, you can change it later. |
| `&x` | Lends `x` to a function, which can only look at it. With `&mut x`, the function can change it. |
| `&x[..n]` | The first `n` items of `x` |
| `Ok(x)` and `Err(e)` | A function that can fail returns one of these two: the answer, or the error. |
| `?` after a call | Is it an error? Then stop here and return that error. If not, go on with the answer. |
| `match x { a => ..., b => ... }` | Looks which form `x` has, and does the part after that `=>`. Put `{ }` around a part with more than one line. |
| `if a == b { ... }` | Does the part only when it is true. There are no round brackets. `!a` means "not `a`". |
| `loop { ... }` | Does the part again and again, until it comes to `break;` |
| `for x in list { ... }` | Does the part for each item |
| `text += &more;` | Adds text at the end |
| A last line without `;` | The value that the function returns |
| `todo!("...")` | A mark for code that is not there yet. The program stops when it comes to it. |

**When the code does not compile**, you see `error`, and no case runs. Read only the first error.
The line with `-->` names the file and the line. A line with `help:` often gives the repair, but not
always. If you do not see it, open the answer of the step.

## 1. See it fail

```powershell
$env:CHIPS_DAY = 1
cargo test -p chips --test days
```

**You see:** `FAILED`, and a list of cases with the reasons. The list has only the red cases, and
one case can have two lines. Cargo counts all the cases as one test. All the cases are red, because
chips has no command `hash` yet. Your work today is to make this list empty.

The guide counts the cases on Windows: **12 are red.** Linux also has cases with pipes and devices,
so you see other numbers there: 18 now, and then 16, 14, 6, 3 and 0 after steps 2, 3, 5, 6 and 7. A
Mac has the numbers of Windows, but no case is red there after step 6. Do step 7 there too.

`CHIPS_DAY` stays set in this window. So from now on you only need the second line.

## 2. Make the command

Make a new file `crates/chips/src/hash.rs`, and put this in it:

```rust
//! The command `chips hash <file>`: prints the SHA-256 of the exact bytes of a file.

use chips_plugin::{Exit, Plugin};
use std::ffi::OsString;
use std::io::{self, Write};

/// The plugin of `chips hash`.
pub struct Hash;

impl Plugin for Hash {
    fn name(&self) -> &'static str {
        "hash"
    }

    fn summary(&self) -> &'static str {
        "Print the SHA-256 of the exact bytes of a file"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        writeln!(err, "chips: usage: chips hash <file>")?;
        Ok(Exit::Usage)
    }
}
```

chips does not know this file yet. Open `crates/chips/src/main.rs`, and make it look like this:

```rust
//! The default build of chips. The list below is all that is in it.

mod hash;

use chips_plugin::Plugin;
use std::process::ExitCode;

fn main() -> ExitCode {
    let plugins: [&dyn Plugin; 1] = [&hash::Hash];
    chips_plugin::main(env!("CARGO_PKG_VERSION"), &plugins)
}
```

Two things are new: the line `mod hash;`, and the list with one plugin in it. Now try your command:

```powershell
cargo run -q -p chips -- hash
```

**You see:** `chips: usage: chips hash <file>`. The compiler also warns that `args` and `out` are
not used. You use them in the next step.

Run the cases again. `no-file-named` and `two-files` are not in the list any more. **10 are red.**

**What did you write?** `Hash` is a **plugin**: a part that adds one command to chips. `main.rs` has
the list of all plugins. When you type `chips hash`, chips looks in that list for the name `hash`,
and calls `run`.

The function `run` is the command. `args` has the words after `chips hash`. You write an answer to
`out`, and a message to `err`. What you return is the exit code: `Exit::Pass` is 0, `Exit::Fail` is
1, `Exit::Usage` is 2 and `Exit::Error` is 3.

## 3. Read the command line

**Write it yourself.** In `run`, look at `args`. There are three possibilities:

| `args` has | Do this |
|---|---|
| Only the word `--help` | Write `Usage: chips hash <file>` to `out`, and return `Exit::Pass` |
| One other word | That is the name of the file. Go on with it. |
| Anything else | What `run` does now |

Use a `match` on `args`:

- Start with `let file = match args {` and end with `};`. The part `[file] => file,` gives you the
  name of the file.
- `[file]` stands for exactly one word. For the help, write `[arg] if arg == "--help"` before it.
- `_` stands for anything else.
- The parts for the help and for anything else leave `run` at once, with `return Ok(...);`.

You cannot go on with the file yet. So put this line at the end of `run`, and Rust accepts it for
now:

```rust
        todo!("hash {}", file.display())
```

<details><summary>Show the answer</summary>

This is the full body of `run`:

```rust
        let file = match args {
            [arg] if arg == "--help" => {
                writeln!(out, "Usage: chips hash <file>")?;
                return Ok(Exit::Pass);
            }
            [file] => file,
            _ => {
                writeln!(err, "chips: usage: chips hash <file>")?;
                return Ok(Exit::Usage);
            }
        };
        todo!("hash {}", file.display())
```

</details>

Run the cases. `help` is green now. **9 are red.**

## 4. Make a fingerprint

Now you change to another **crate**. A crate is one package of Rust code. `hash.rs` is in the crate
`chips`: it reads the command line and prints. The crate `chips-core` only computes. People must
trust that part, so it stays small enough to read in full. [The
architecture](../../docs/architecture.md) says more.

`chips-core` uses the crate `sha2` for the mathematics.

At the end of `crates/chips-core/Cargo.toml`, add:

```toml
[dependencies]
sha2 = { version = "0.11.3", default-features = false }
```

At the end of `crates/chips-core/src/lib.rs`, add this frame. It has a test with the published
answer for the text `abc`:

```rust
use sha2::{Digest, Sha256};
use std::io::{self, Read};

/// Reads every byte of `reader` and returns its SHA-256 fingerprint: 64 characters, 0-9 and a-f.
///
/// # Errors
///
/// The first read error of `reader`. Then there is no fingerprint.
pub fn sha256_hex(mut reader: impl Read) -> io::Result<String> {
    todo!("read the bytes and hash them")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abc_has_the_published_fingerprint() {
        assert_eq!(
            sha256_hex(&b"abc"[..]).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
```

Run only this test. It fails, because there is still a `todo!` in the function:

```powershell
cargo test -p chips-core
```

**Write it yourself.** Put your code in place of the `todo!` line:

1. Make a hasher with `Sha256::new()`.
2. Make a buffer of 64 KiB: `[0; 64 * 1024]`.
3. In a loop, call `reader.read(&mut buffer)?`. It gives the number of bytes that it read.
4. When that number is 0, the file is at its end. Leave the loop.
5. If not, give these bytes to the hasher with `hasher.update(&buffer[..n])`. Give it only the bytes
   that you read, and not the full buffer.
6. After the loop, make an empty text with `String::new()`. `hasher.finalize()` gives 32 bytes. For
   each `byte`, add `&format!("{byte:02x}")` to the text: two characters.
7. Return the text with `Ok(...)`.

Why a loop, and not the full file at one time? A file can be larger than the memory of the computer.

<details><summary>Show the answer</summary>

This is the full body of `sha256_hex`:

```rust
    let mut hasher = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    loop {
        let n = reader.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    let mut text = String::new();
    for byte in hasher.finalize() {
        text += &format!("{byte:02x}");
    }
    Ok(text)
```

</details>

Run the test again. **You see:** `abc_has_the_published_fingerprint ... ok`.

## 5. Put the two together

In `crates/chips/Cargo.toml`, add a line below `[dependencies]`:

```toml
chips-core = { path = "../chips-core" }
```

In `crates/chips/src/hash.rs`, the lines with `use` become these:

```rust
use chips_core::sha256_hex;
use chips_plugin::{Exit, Plugin};
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Write};
```

**Write it yourself.** Put three lines in place of the `todo!` line in `run`:

1. Open the file with `File::open(file)?`, and give it to `sha256_hex`. That can fail too, so it
   also needs a `?`.
2. Write the fingerprint to `out` with `writeln!`.
3. Return `Ok(Exit::Pass)`.

<details><summary>Show the answer</summary>

```rust
        let hash = sha256_hex(File::open(file)?)?;
        writeln!(out, "{hash}")?;
        Ok(Exit::Pass)
```

</details>

Now make a file and ask two programs for its fingerprint. The second one knows nothing about chips:

```powershell
[IO.File]::WriteAllText("$PWD\target\abc.txt", "abc")
cargo run -q -p chips -- hash target/abc.txt
(Get-FileHash target/abc.txt).Hash.ToLower()
```

**You see:** `ba7816bf…` two times, and all 64 characters are the same. Your program works!

Run the cases. **3 are red:** `a-folder`, `missing-file` and `a-device-of-windows`. On Linux,
`a-device`, `a-pipe` and `a-link-to-a-pipe` are red too. The two with a pipe wait for a long time,
because your program waits for data. Step 7 repairs that.

## 6. Say which file is wrong

Look at the message of the case `missing-file`. chips says that it cannot find the file, but not
which file. Try it:

```powershell
cargo run -q -p chips -- hash not-here.txt
```

**Write it yourself.** First add this line below the other lines with `use`:

```rust
use std::path::Path;
```

Then put this small function at the end of `hash.rs`, after the last `}`:

```rust
/// The fingerprint of the file at `path`.
fn fingerprint(path: &Path) -> io::Result<String> {
    sha256_hex(File::open(path)?)
}
```

Now change the three lines of step 5. Use a `match` on `fingerprint(Path::new(file))`:

- `Ok(hash)`: do what you did before.
- `Err(e)`: write `chips: cannot read `, the name of the file and `e` to `err`. Return
  `Ok(Exit::Error)`. Write the name with `file.display()`, as in the `todo!` line of step 3.

<details><summary>Show the answer</summary>

```rust
        match fingerprint(Path::new(file)) {
            Ok(hash) => {
                writeln!(out, "{hash}")?;
                Ok(Exit::Pass)
            }
            Err(e) => {
                writeln!(err, "chips: cannot read {}: {e}", file.display())?;
                Ok(Exit::Error)
            }
        }
```

</details>

Run the cases. **1 is red:** `a-device-of-windows`. On Linux, 3 are red: `a-device`, `a-pipe` and
`a-link-to-a-pipe`. Step 7 repairs them.

## 7. Only a file has a fingerprint

The puzzle says that only a regular file has a fingerprint. Windows has a device with the name
`NUL`, and the last red case asks for its fingerprint. On Linux, the device is `/dev/null`. Do the
same:

```powershell
cargo run -q -p chips -- hash NUL
```

**You see:** `e3b0c442…`. That is wrong! `NUL` is not a file, so there is no answer. `e3b0c442…` is
the fingerprint of no bytes at all, so a wrong answer looks like a good one.

**Write it yourself.** In the function `fingerprint`, look at the path before you open it:

1. `fs::metadata(path)?` tells you about the path, and `.is_file()` says if it is a regular file.
2. When it is not, return `Err(io::Error::other("not a regular file"))`.
3. Change the line `use std::fs::File;` to `use std::fs::{self, File};`.

<details><summary>Show the answer</summary>

```rust
/// The fingerprint of the file at `path`. Only a regular file, or a link to one, has one.
fn fingerprint(path: &Path) -> io::Result<String> {
    // Look before you open: opening a pipe can wait for data that never comes.
    if !fs::metadata(path)?.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    sha256_hex(File::open(path)?)
}
```

</details>

Ask for `NUL` again. **You see:** `chips: cannot read NUL:` and a reason. This line says 3:

```powershell
$LASTEXITCODE
```

On Windows, the reason for `NUL` comes from Windows. To see your own text, ask for a folder:

```powershell
cargo run -q -p chips -- hash days
```

Run the cases. **You see:** `test result: ok`, and no case is red.

## 8. Try a very large file

The puzzle allows less than 64 MiB of memory for a file of 1 GiB. Make one, and hash it with a fast
build:

```powershell
$f = [IO.File]::Create("$PWD\target\big.bin"); $f.SetLength(1GB); $f.Close()
cargo build -q --release
$p = Start-Process target\release\chips.exe "hash target\big.bin" -NoNewWindow -PassThru
$most = 0; while (-not $p.HasExited) { $p.Refresh(); $most = [Math]::Max($most, $p.PeakWorkingSet64) }
"{0:N1} MiB" -f ($most / 1MB)
Remove-Item target\big.bin
```

**You see:** a fingerprint, and then a small number of MiB. Your loop never holds more than 64 KiB
of the file.

## 9. Finish

```powershell
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test -p chips --test days
```

`cargo fmt` puts your code in the common form, and `cargo clippy` looks for weak places in it.

**You see:** no warning, and `test result: ok`. If not, repair it first. Then commit:

```powershell
git add -A
git commit -m "Day 1: chips hash"
```

Do you play in a fork? Then push:

```powershell
git push
```

Open **Actions** in your fork, and wait for the job "Day 1". Is there no such job? Then a case fails
there, and the page of the pipeline says which one. When it is green, [the page of day
1](https://typebox.github.io/chips/days/01-the-fingerprint-of-a-file/index.html#cases) on the
website says that the day is solved. Do you play without a fork? Then mark the day yourself on that
page.

**That was day 1.**

You now have a program that tells two files apart when only one byte is different. Each later day
uses it.

## Go on with day 2

[Day 2](../02-one-fingerprint-for-many-files/README.md) and the later days have no guide. You know
the way now:

1. Read the puzzle.
2. Set `CHIPS_DAY` to 2, and run the cases.
3. Make a new file next to `hash.rs`, and put its plugin in the list of `main.rs`. The list then has
   2 plugins, so write `2` in place of `1`.
4. Repair the first red case. Run the cases again, until none is red.

Do you want to know more about day 1? [The record](BUILD.md) says how an AI model did it.
