# Who wrote the code of day 14

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | Two times `claude-sonnet-5-6`: a critic, and a player who solved the day |
| Code | `claude-haiku-5-5`, in three rounds |
| Review of the code | Two times `claude-opus-5-6`, which did not know what the judge had found |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the day on the first run. The critic tried 84 wrong
programs, and 57 of them passed the cases. The puzzle got 55 more cases and clearer sentences, and
then no such program passed.

**The build, 2027-01-01.** Haiku needed 2 tries for the right answers, and a third one for the time.
Try 1 passed all 217 cases, and each answer on random repositories was right. But the judge and the
two reviewers found faults that no case showed:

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

**Try 3, for the time.** Think of a wrong word with a thousand words, and a document of 1 MiB that
repeats its first word all the time. Try 2 needed 22 seconds for it, and try 3 needs 0.3 seconds.
First we wrote this in the record and left it. Then the user of the project asked for it. So the
time is a promise now: [Words Reads Each Text One
Time](../../docs/epics/words/requirements/RQ-words-reads-each-text-one-time.md).

Haiku needed one more try. It reads each wrong word from its end to its start, and it goes through
the text one time, from the end too. It also found a second reason that the judge did not see: chips
wrote each line of a long answer on its own. The judge ran these checks on try 3.

| Judge | Version | Verdict |
|---|---|---|
| 32 pairs of a strange dictionary and a strange text, with 512 KiB and with 1 MiB | Windows 11 | At most 3 seconds each. Try 2 was slower for at least 12 of them. |
| The cases of days 0 to 14 | Ubuntu 24.04 x86_64 | All pass |
| The second program, on 10249 random repositories | Ubuntu 24.04 | The same answer each time, with 78083 wrong words |
| A test in the code: the quick way against the plain way, on 2000 random texts | Rust 1.100.1, Windows | Pass |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

The other checks in the first table did not run again.

**What nobody tested.** The second program is from the same author as the rules. So it finds a
mistake in the code, but not a mistake in the rules. And no person has read the code yet.

## The receipts of this day

Eight receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips),
one for each requirement with a case. The build of day 13 wrote them for the build of try 2, made
with `cargo build --release` on Ubuntu 24.04 x86_64. Try 3 has no receipts of its own yet. Nobody
signed the receipts yet.
