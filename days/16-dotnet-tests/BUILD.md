# Who wrote the code of day 16

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | Two times `claude-sonnet-5-6`: a critic, and a player who solved the day |
| Code | `claude-haiku-5-5`, in three rounds |
| Review of the code | Two times `claude-opus-5-6`, which did not know what the judge had found |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the day. It found that the puzzle did not say that a slow
answer counts, and that one sentence had two meanings. The critic found that C# starts a format at
the first `:` of `::`, and our rule said something else. All of this is corrected. We wrote 119
wrong programs on purpose, and the cases catch all of them.

**The build, 2027-01-01.** Haiku made 3 tries, and each one passed all the cases.

- **Try 1** gave right lists for real C#. But the judge and both reviewers found one slow kind of
  file: many constants with the same name, and many tags with that name. Two files of 1 MiB needed
  about 10 seconds. The reviewers also found comments that were not true, and messages that did not
  say what to correct.
- **Try 2** repaired all of that. But it read a string that starts with `@$"""` as a raw string, and
  so it refused correct C#. No case had such a string. The random test found it, and now there is a
  case for it.
- **Try 3** reads that string right, and keeps each file in memory only one time.

The judge ran these checks on try 3.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 16 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 2369 pass. 117 of them run only on Linux. |
| A second program with the same rules, on 72880 random files | Ubuntu 24.04 | The same answer each time |
| Roslyn, the compiler of C#, on 273 files of other people with tags that we put in | .NET SDK 10.0.202, Windows 11 | The same 984 tests, on the same lines |
| Roslyn, on 2259 random files that it can read | .NET SDK 10.0.202, Windows 11 | The same 1267 tests |
| 47 kinds of files of 1 MiB with strange text, such as only `$`, and 3000 files with 90000 tests | Ubuntu 24.04 | At most 3 seconds each |
| Files and folders with no permission, links, a pipe and a full disk | Ubuntu 24.04, not as root | All right |
| `dotnet test` with xUnit, on two tests with the class of the puzzle | xUnit 2.9.3, Windows | It compiles, and both tests run |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**What we know and left.** chips keeps the text and the parts of all files in memory, because a
constant can be in any of them. 20 files of 1 MiB with ordinary lines need about 140 MiB. A constant
that chips does not see, such as one with the type `System.String`, can have the same name as one
that it sees. Then chips takes the wrong one. The lens of the requirement says this.

**What nobody tested.** We tried the class only with xUnit, and not with NUnit, MSTest or TUnit. No
person has read the code yet.

## The receipts of this day

Ten receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips), one
for each requirement with a case. `RQ-dotnet-compiler-reads-the-same-tags` has no case, because its
judge is Roslyn, so it has no receipt. The build of day 15 wrote the receipts for the build of try
3, made with `cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
