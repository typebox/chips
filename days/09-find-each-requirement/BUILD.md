# Who wrote the code of day 9

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | Two times `claude-sonnet-5-6`: a critic, and a player who solved the day |
| Code | `claude-haiku-5-5`, in two rounds |
| Changes to the code by somebody else | None |

**Before the build, 2026-12-31.** The critic found 16 kinds of wrong program that passed all the
cases. One of them did not look in a folder with the name `node_modules`. The puzzle got 16 more
cases. The puzzle and a requirement disagreed about one message, and now they agree. Nobody changed
the puzzle or a case between the start and the end of the build.

**The build, 2026-12-31.** Haiku needed 2 tries. Try 1 passed all the cases and all the random
folders. Then the judge read the code and found an error that no case shows. On Windows, chips
refused each file with a mark that links have. A file in a cloud folder can have that mark too, and
it is not a link. Haiku removed that check in try 2. The standard library of Rust already sees links
and junctions.

The judge ran these checks on try 2, after the builder stopped.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 9 | Rust 1.100.1, on Windows x86_64 and on Ubuntu 24.04 x86_64 | All 815 pass |
| A model in Python, on 8018 random folders | Ubuntu | The same list each time, and the same wrong files in the same order. The folders have links, unclear names and errors. |
| Folders that chips cannot read | Ubuntu, as a user who is not root | chips ends with 3 and names the folder |
| Which files chips opens | The messages of Linux about opened files | Each requirement one time, and no other file |
| 1500 folders, each in the one before | Ubuntu | Pass |
| Pipes and a full disk | Ubuntu | A pipe as a requirement and a full disk end with 3 |
| A junction | Windows 11 | chips refuses it and names its path |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

Nobody tested a real file in a cloud folder, or a symbolic link on Windows. For these, the judge
read the code.

## The first receipts

With this day, chips records its own evidence. There is one receipt for each requirement of this day
that has a case. Since day 10, they are in the folder `chips.lock`. The build of day 8 wrote them,
and not the build that they are about.

- The verdict comes from `cargo test`, which ran the cases.
- The build is the one of try 2, made with `cargo build --release` on Ubuntu 24.04 x86_64. Your own
  build has another fingerprint, because its folder and its computer are not the same.
- Two requirements have no case, so they have no receipt: links and unclear names.
- **Nobody signed them yet.** A receipt with no signature says what a tool found. It does not say
  that a person stands behind it.
