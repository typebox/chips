# The days

Each folder is one day: a puzzle (`README.md`) and the cases that say when the day is solved
(`cases/`). Read them in order. Each day needs only the days before it.

Some days have a `GUIDE.md` too. It leads you through the code step by step.

A case tests a build from outside, so a build in any language can pass it.

| File of a case | Meaning |
|---|---|
| `args` | The command line, one argument on each line. An empty line is an empty argument. An empty file means no argument. |
| `line-end` | Optional. A mark, such as `<LF>`. chips gets a `\n` in each place where `args` has this mark. |
| `exit` | The expected exit code. |
| `stdout` | Optional. The exact standard output. A Windows line end counts as `\n`. |
| `stdout-sha256` | Optional. The fingerprint of standard output, with no change to a byte. |
| `stdout-has`, `stderr-has` | Optional. Each line must be somewhere in that output. |
| `stderr-starts` | Optional. For each line, standard error has a line that starts with it, in this order. |
| `stderr-lacks` | Optional. No line of it can be in standard error. |
| `stderr-lines` | Optional. The exact number of lines on standard error. |
| `linux.sh` | Optional. A script that makes what Git cannot hold on each computer, such as a pipe or a link. It runs in the new folder before chips. A case with this file runs only on Linux. |
| `not-utf8` | Optional, with `linux.sh`. A mark, such as `<FF>`. chips gets the byte FF in each place where `args` has this mark. |
| `stdout-to` | Optional, with `linux.sh`. The file that standard output goes to, such as `/dev/full`, which acts as a full disk. |
| `server` | Optional. A false server runs for this case, on this computer only, and sends these exact bytes back to each call. In `args`, in the output and in the files, `@SERVER@` stands for its address. Each variable for a proxy has an address where nothing is, so chips must not use one. |
| `server-got` | Optional, with `server`. The one call that the server must get: its first line, the headers `anthropic-version`, `content-type` and `x-api-key`, an empty line, and the exact body. A header that asks for a compressed reply is wrong here, and so is the key in another header. Without this file, chips must not call the server. |
| `at-call/` | Optional, with `server`. The files that chips wrote already when the call arrives at the server. No other file is new then. |
| `key` | Optional. The value of `ANTHROPIC_API_KEY` for this case. Without this file, chips gets no such variable, also when your computer has one. |
| `proves` | The requirements that the case shows, one id on each line. |
| `files/` | Optional. chips runs in a new folder that holds a copy of these files. |
| `after/` | Optional. The files that chips must write, with their exact bytes. |

After each case, the folder has the files of `files/` and `after/` and no other file. The same is
true for the folders. A file that is only in `files/` must have the same bytes and the same date as
before. A file in `after/` with the bytes that it already had must also keep its date. So most cases
show that chips writes nothing.

Some days have a proof too. `PROOF.md` in the folder of the day says what it proves, and `proof/`
holds it. It is for the build in this repository. Another build needs only the cases, and you can
leave each proof out.

Run all the cases against the build in this repository:

```sh
cargo test -p chips --test days
```

To run the cases of one day only, set `CHIPS_DAY` to its number. To test your own build, set
`CHIPS_BIN` to its full path. Then run the same command. The program that runs the cases is
`run.rs`. It takes no code from the build that it tests.

On Windows and macOS, the cases with `linux.sh` do not run, so a day can be green there and red in
the pipeline. The pipeline decides.

A case with `linux.sh` or `server` stops a build that runs for more than 20 seconds. So a build that
waits for a pipe fails, and it does not stop the other cases. A case with `stdout-to` has no such
limit.

Some things have no case, such as a very large file. The puzzle says which ones, so check them
yourself.

## Check your program by hand

Each puzzle compares chips with a tool that knows nothing about chips. You need this for no case,
but it shows you that your program is right.

**On Windows, use Git Bash for these commands.** It comes with Git, and it has `sha256sum` and
`ssh-keygen`. PowerShell has no `<`, and its older versions store other bytes with `>`.

First make your program, in the folder of your copy. The second line makes `chips` start your
program. It counts only for this window:

```sh
cargo build
export PATH="$PWD/target/debug:$PATH"
```

Run `cargo build` again after each change of the code.

Then make a folder to try things in. Git does not look at it:

```sh
mkdir -p target/try
cp days/05-an-item-of-evidence/cases/good/files/* target/try
cd target/try
```

Now you have a requirement, `door.md`, and a small file `app` that takes the place of a build. The
commands of days 2 to 8 run in this folder. Each day uses the files that you made on the days
before.

Days 4 to 6 also read the output with Python and PyYAML. This installs PyYAML:

```sh
python3 -m pip install pyyaml
```

On Windows, write `python` in place of `python3`.
