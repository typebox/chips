# Who wrote the code of day 24

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | `claude-sonnet-5-6`, a player who solved the day. `claude-opus-5-6`, one reviewer who planted errors and one critic |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | Two times `claude-opus-5-6`. The two did not know of each other |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the day from its text, and passed each case at the first
run. There were 154 cases then. The reviewer planted 56 errors in a build that was right, and 49 of
them passed the cases. So the day has 193 cases now. We also wrote 87 wrong programs on purpose, and
the cases catch all of them.

**The build, 2027-01-02.** Haiku made 2 tries, and each one passed all the cases.

- **Try 1** is the crate `chips-ask`. It has the two commands, and the library `ureq` makes the
  call. No reviewer saw it print a text that was not complete, send a call two times, or show the
  key.
- **The reviewers found smaller points.** `chips reply ""` read the folder in which chips runs, and
  nobody had named that folder. One test said that no message has the key, but it never looked at a
  message. And some comments said more than the code does.
- **Try 2** repairs them.

The judge ran these checks on try 2.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 24 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 4014 pass. 232 of them run only on Linux. |
| A second program, on 5,346 random calls and records | Python, on Ubuntu 24.04 | The same answer each time |
| The second program of day 23, on 8,258 random questions | Python, on Ubuntu 24.04 | The same answer each time |
| A reply of 15 MiB, one of 16 MiB, and one with a byte more | Unit tests, on Windows and Linux | Two are kept, and the third one is refused |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

A reviewer also made a strange server for try 1. It sent 500 damaged replies, redirects, and replies
that stop too early. Each time there was one call, and the key was in no output and in no file.
chips refused a certificate that nobody trusts before it sent the request.

**What we know and left.** A reply can come with no length. When the connection then breaks, `ureq`
says that the reply is complete, and it has no setting for this. So chips can keep a cut reply in a
full record. It does not print a cut text, because a JSON object that is cut is no JSON.

**What nobody tested.** No one called the real service: that needs a key and costs money. Nobody
waited for 10 minutes: a reviewer saw the limit work in a copy with 3 seconds. Nobody tested a full
disk. No person has read the code yet.

## The receipts of this day

Eight receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips),
one for each requirement. The build of day 23 wrote them for the build of try 2, made with
`cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
