# Who wrote the code of day 14

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | Two times `claude-sonnet-5-6`: a critic, and a player who solved the day |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | Two times `claude-opus-5-6`, which did not know what the judge had found |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the day on the first run. The critic tried 84 wrong
programs, and 57 of them passed the cases. The puzzle got 55 more cases and clearer sentences, and
then no such program passed.

**The build, 2027-01-01.** Haiku needed 2 tries. Try 1 passed all 217 cases, and each answer on
random repositories was right. But the judge and the two reviewers found faults that no case showed:

- A wrong word can have more than one word. With some thousand words in it, chips stopped with no
  answer.
- A decision in the folder of the dictionary got two lines when it was not in UTF-8. The rule is one
  line for each file.
- A tab next to the term was right for chips, but the rule names only spaces. The private solution
  of the judge had the same fault.
- Some code did again what the core does already.

The day got five new cases for this, and two requirements got clearer sentences. That was after try
1. Haiku did not see the new cases. It got the list of faults, and try 2 passes them all. The judge
ran these checks on try 2.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 14 | Rust 1.100.1, on Windows x86_64 and on Ubuntu 24.04 x86_64 | All 1856 pass. 93 of them run only on Linux. |
| A second program with the same rules, on 10011 random repositories | Ubuntu 24.04 | The same answer each time, with 76237 wrong words |
| `grep -niw`, on a part of these answers | Ubuntu 24.04 | It finds the words too. 17 of them are next to a `_`. |
| `pulldown-cmark`, a parser of Markdown, on our own 332 documents | Windows 11 | The same 7036 words of text |
| 38 documents of 1 MiB with strange text, such as only backticks | Windows 11 | At most 2 seconds each |
| Files and folders with no permission, links and a full disk | Ubuntu 24.04, not as root | All right |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**What is slow.** Think of a wrong word with a thousand words, and a document of 1 MiB that repeats
its first word all the time. Then chips needs more than 12 seconds. The answer is right, and no
person writes such a text. So we left it.

**What nobody tested.** The second program is from the same author as the rules. So it finds a
mistake in the code, but not a mistake in the rules. And no person has read the code yet.

## The receipts of this day

Eight receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips),
one for each requirement with a case. The build of day 13 wrote them for the build of try 2, made
with `cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
