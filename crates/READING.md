# Read the code behind a yes

AI models wrote this code. Nobody has read all of it yet. This guide helps a person to do that.

One kind of mistake matters most: **a yes that is false**. A wrong no costs time. A wrong yes sends
a program to people, and nobody looks again. So this guide starts where the yes comes out, and
follows it back to the files that it came from.

This page names parts of the answers of the days. Do you still want to solve them yourself? Then
read it later.

## Before you start

- **You need** this repository, [Rust](https://rustup.rs), an editor, and a paper for questions. You
  do not have to write Rust. [The table in day
  1](../days/01-the-fingerprint-of-a-file/GUIDE.md#the-rust-that-you-need-today) has the first
  signs, and [the table below](#more-signs-of-rust) has the others.
- **Read [what a yes does not say](../docs/introduction.md#what-a-yes-does-not-say) first.** These
  are known limits. You look for the other ones.
- **Write down the commit** that you read: `git log -1 --format=%h`. Your answer is about this
  commit and no other one.
- **Skip the tests at first.** In a file, they start at the line `#[cfg(test)]`. The numbers of
  lines below do not count them.
- **Do not trust the comments.** A model wrote them too. Read the code, say what it does, and then
  compare that with the comment.
- **Take one part at a time**, and stop when you are tired. Read part 1 first. When the answer to a
  question is in the code of another part, the question says so.

Four exit codes come back everywhere: `Exit::Pass` is 0, a yes. `Exit::Fail` is 1, a no.
`Exit::Usage` is 2, a wrong command line. `Exit::Error` is 3, no answer.

## More signs of Rust

| Sign | Meaning |
|---|---|
| `Some(x)` and `None` | A value, or nothing. There is no `null`. |
| `let Some(x) = y else { ... };` | Is there a value? Then `x` is that value. If not, do the part and leave. |
| `if let Ok(x) = y { ... }` | Does the part only when `y` has the form `Ok`. Then `x` is the value in it. |
| `a => ...` with `if` before the `=>` | This form counts only when the `if` is true too |
| `_` | Everything else, or a value that nobody needs |
| `\|e\| ...` | A small function with the input `e`, as `e => ...` in C# and JavaScript |
| `.map_err(f)` | Changes the error with `f`, and leaves a good value as it is |
| `.and_then(f)` | Does `f` only when there is no error until now |
| `.ok_or_else(f)` | Makes an error from a `None` |
| `.unwrap_or_default()` | Takes the value. When there is none, takes an empty one. **Look closely: this hides a no.** |
| `Ok(())` | It worked, and there is nothing to say |
| `b"pass"` | The bytes of the text, and not the text |
| `1 << 20` | 1,048,576: the number of bytes in 1 MiB |
| `<'a>` | Says how long a loan lives. You can read past it. |
| `impl Plugin for Gate` | The functions that make `Gate` a `Plugin`, as with an interface |

## How to read each part

1. Read **the promise**. It says what must be true.
2. Read the files in the order of the list.
3. Answer **the questions** on paper. Point to the line that gives the answer. "I think so" is not
   an answer.
4. Do **the break**. Before you run it, say which answer changes. Then run the cases, and look if
   they see it. This shows that you understood the code, and that the cases protect it.
5. Write your line in [the log](#the-log).

For a break, change the code and run the cases of one day. This is for PowerShell. In another shell,
the first line is `export CHIPS_DAY=13`. Put the day of your break in place of 13.

```powershell
$env:CHIPS_DAY = 13
cargo test -q -p chips --test days
```

Then take the change back. Name the file that you changed, because your lines in the log are below
`crates` too. This is for the break of part 1:

```powershell
git restore crates/chips-gate/src/lib.rs
$env:CHIPS_DAY = $null
```

The second line lets the cases of all days run again. In another shell, it is `unset CHIPS_DAY`.

## The parts

| Part | What it does | Lines | How a mistake becomes a false yes |
|---|---|---|---|
| [1](#part-1-where-the-yes-comes-out) | Gives the yes of `chips gate` | 400 | At once |
| [2](#part-2-who-signed-it) | Checks a signature | 390 | At once |
| [3](#part-3-what-the-receipt-says) | Reads a receipt | 300 | It reads another value than the person saw |
| [4](#part-4-the-folder-of-receipts) | Reads the lock | 340 | It hides a wrong file, or mixes two requirements |
| [5](#part-5-which-requirements-are-there) | Finds the requirements | 610 | It misses one, and nobody asks for it |
| [6](#part-6-the-doors) | Opens files and starts commands | 200 | It hides an error |
| [7](#part-7-how-a-receipt-is-made) | Makes and checks one receipt | 540 | A person signs a text that is not true |
| [8](#part-8-the-full-gate) | Adds waivers, debts, approvals and the question of `chips.byhand` | 1650 | At once |

Do you have time for only one part? Take part 1. For two? Take part 2 as well. Parts 1 to 6, about
2200 lines, are the code of `chips gate`. Part 8 stands on all of them, so read it last.

## Part 1: where the yes comes out

**The promise:** `chips gate <folder> <build> <signers>` ends with 0 only when each requirement has
a receipt. The receipt is for these exact bytes, and a listed person signed it.

**Read** [chips-gate/src/lib.rs](chips-gate/src/lib.rs) in this order:

1. The forms `Finding`, `Compared`, `Inputs` and `Files`
2. `gate`, at the end of the file
3. `read_files`
4. `read_inputs_from`, and the small functions that it calls
5. `compare_receipt`, with `check_signed` and
   [chips-core/src/agreement.rs](chips-core/src/agreement.rs)
6. `write_answer`

`check_signed` returns two results, one in the other. The outer one says if chips could do the
check. The inner one is the answer: a name, or the reason for a no. The `?` takes off only the outer
one.

**The questions:**

1. In `write_answer`, one line gives `Exit::Pass`. What must be true to come there?
2. Each row of the list must end as a yes or as one or more findings. Is there a way through
   `compare_receipt` in which a row gives neither?
3. What does the gate say for a folder with no requirements? Which function makes sure of that?
   (Look at the end of `check_folder`, in part 5.)
4. `read_files` calls `read_inputs` with the list `wrong`. What happens when the lock has a problem,
   and the build and the signers are good?
5. The id is in both `Points` of `compare_receipt`, and it comes from `row` both times. So this
   comparison of the ids can never say no. Which code makes sure that the receipt is for this id?
   (Part 4 has it.)
6. Which bytes does the signature check get: those that were read for the values, or a second read?
   (`check_entry`, in part 4, keeps them.)
7. `Agreement` has a function `is_current`, and the gate does not use it. Which lines do that work
   here? Do they ask for the same three points?
8. `gate` can return an error in place of an answer. Which exit code is that? (Part 6 shows where.)

**The break:** in `compare_receipt`, delete the three lines of `if !agreed.build`. Day 13.

## Part 2: who signed it

**The promise:** the answer is yes only when a key in the list signed exactly these bytes, for
exactly this purpose.

**Read**, all in `chips-core/src`: [signature.rs](chips-core/src/signature.rs),
[signers.rs](chips-core/src/signers.rs), [ssh.rs](chips-core/src/ssh.rs),
[base64.rs](chips-core/src/base64.rs), and `hash_of` in [lib.rs](chips-core/src/lib.rs). The table
of [day 3](../days/03-is-this-signature-good/README.md) says what the bytes mean. Put it next to
`parse_signature`.

1. `Check::Yes` is made on one line. Write down each test that comes before it.
2. Two keys come into the check: the one in the signature file, and the one in the list. Which one
   does the mathematics use? Does it matter?
3. Somebody gives a signature of Ana for the purpose `release`. Which line stops it?
4. What are the signed bytes? Compare the five parts in `check_signature` with the text of day 3.
5. Two texts for one meaning are a danger. Can the same signature have two forms that chips takes?
   Look at the spare bits in `base64.rs`, and at `is_empty` in `parse_signature`.
6. What does chips do with a list in which one line is wrong? And with a list in which two names
   have one key?
7. `verify_strict` and not `verify`: [the
   decision](../docs/epics/signature/decisions/DD-ed25519-dalek-checks-signatures.md) says why. Do
   you agree?

**The break:** in `check_signature`, delete the three lines that give `Reason::OtherPurpose`. Day 3.

## Part 3: what the receipt says

**The promise:** a receipt has seven lines in one fixed form. What chips reads is what a person
sees.

**Read:** [chips-core/src/receipt.rs](chips-core/src/receipt.rs),
[chips-core/src/evidence.rs](chips-core/src/evidence.rs), and `is_title` with the function below it
in [chips-core/src/requirement.rs](chips-core/src/requirement.rs).

1. Can a receipt have a second line `build-sha256:`? Where does chips stop?
2. What comes after the seventh line, and which line of the code asks?
3. Can a value hold a sign that moves the text on your screen, so that you see another text than
   chips reads? Look at what `is_forbidden_at` stops, and then think about what it does not stop.
4. A fingerprint with capitals, such as `BA78…`, is the same number. What does chips say, and is
   that good?
5. Who uses `tool` and `tool-version` after they are read?
6. `read_receipt` does not ask how large the file is, or if it is UTF-8. Who does? Find each call of
   `read_receipt`, and look if that check comes first.

**The break:** in `read_receipt`, change `true` to `false`. Say first what a receipt can say then.
Day 7.

## Part 4: the folder of receipts

**The promise:** each file in `chips.lock` is the receipt or the signature of the requirement in its
name. Each other file is an error, except a name that starts with a dot.

**Read:** [chips-lock/src/lock.rs](chips-lock/src/lock.rs), up to `const NAMES`. The rest writes
files, and no gate uses it.

1. Look for each `return` and each `continue` in `fill` and in `check_entry`. Does each one leave a
   line in `problems`? The function `refuse` adds one. Which ones add none, and is that right?
2. A name that starts with a dot is skipped with no message. Can that hide something from you?
3. Somebody copies the receipt of `RQ-one-door` to `RQ-back-door.txt`, with its signature. Which
   line stops it? Is there a second one, in part 1?
4. A signature that chips cannot read: does it give "no signature" or "no answer"? Why is that
   different? (`read_inputs_from`, in part 1, decides.)
5. The folder is read one time, and the files after that. What can change between the two? What is
   the worst that can come from it?

**The break:** in `read_receipt_values`, delete the three lines with `item.id != id.as_bytes()`. Day
13. Some cases are red now. But does one of them get a yes? Say which other test still works.

## Part 5: which requirements are there

**The promise:** each requirement below `docs` is in the list, or chips gives no answer. This part
is quiet when it is wrong: a requirement that is not in the list is one that nobody asks for.

**Read:** [chips-find/src/walk.rs](chips-find/src/walk.rs),
[chips-core/src/tree.rs](chips-core/src/tree.rs), and then the rest of
[chips-core/src/requirement.rs](chips-core/src/requirement.rs).

1. Make a list of each way in which a file or a folder is skipped with no message. In `walk.rs` and
   in `tree.rs`, look for `continue`, for `None => {}` and for `Ok(None)`. For each one: is there a
   line in `wrong`?
2. Now be the person who wants to hide a requirement. Which way of your list do you take? Would the
   team see it?
3. What happens with a folder that chips cannot read, and with a link? And with a name that is not
   UTF-8, or that ends with a dot? Does the list still come out?
4. Two files have the same id. Where does chips see that, and does it depend on the order of the
   files?
5. The header of a requirement can have two ids, or an id with a space after it. What does
   `read_requirement` do?
6. The fingerprint and the id must come from the same bytes. Which line shows that they do?

**The break:** in `check`, delete the three lines with `if *name != format!("{id}.md")`. Day 9.

## Part 6: the doors

**The promise:** an error never becomes a yes. Output that did not arrive is not an answer.

**Read:** [chips-core/src/file.rs](chips-core/src/file.rs),
[chips-plugin/src/lib.rs](chips-plugin/src/lib.rs) without the part from `Line` to `GateQuestion`,
and `sha256_hex` and `hash_of` in [chips-core/src/lib.rs](chips-core/src/lib.rs).

1. A command returns an error and no `Exit`. Which number does the process end with?
2. The disk is full when the gate writes its yes. Which two places see that, one here and one in
   `write_answer`? The case `output-on-a-full-disk` of day 13 tries it, and only on Linux.
3. What does `hash_of` do with an error in the middle of a file? One kind of error does not end the
   read: why is that safe? And what if the file became shorter?
4. `open_regular` looks at the path first and opens it after that. What can happen between the two?
   Can it make a false yes, or only a wait?
5. Two plugins have the same name. What does chips do, and for which commands?

**The break:** in `file_bytes`, change `max as u64 + 1` to `max as u64`. What does chips say then
about a requirement of 2 MiB? The size is tested in `text_of`, in part 5. Day 5.

## Part 7: how a receipt is made

**The promise:** chips writes a receipt only when the requirement, the build and the evidence agree.
The receipt is the text that a person signs.

**Read**, all in `chips/src`: [evidence.rs](chips/src/evidence.rs),
[receipt.rs](chips/src/receipt.rs), [verify_receipt.rs](chips/src/verify_receipt.rs),
[check.rs](chips/src/check.rs) and [main.rs](chips/src/main.rs).

1. `chips check` and `chips gate` answer the same question for one receipt. Can they give two
   different answers? Compare `check.rs` with `compare_receipt` of part 1, and with
   `read_receipt_values` and `read_signed` of part 4. Can one say yes when the other does not?
2. Can something be on standard output when `chips receipt` ends with 1?
3. Each file is read one time. Look for a second read of the same file in `check.rs`.
4. Which words of the receipt come from a person, and which ones did chips compute?
5. `main.rs` has three lists by hand: the finders, the gate questions and the plugins. What happens
   when a finder is missing in the first one? And when a gate question is missing in the second one,
   but its folder is there? (Part 8 has the answer.)

**The break:** in `receipt.rs`, delete the four lines with `item.verdict != b"pass"`. Day 6.

## Part 8: the full gate

**The promise:** the full gate can only add a reason for a no, except for a signed waiver whose last
date is not past.

**Read**, in this order:

- [chips-waivers/src/lib.rs](chips-waivers/src/lib.rs), with [waiver.rs](chips-core/src/waiver.rs)
  and [date.rs](chips-core/src/date.rs)
- The part about the gate question in [chips-plugin/src/lib.rs](chips-plugin/src/lib.rs)
- [chips-full-gate/src/lib.rs](chips-full-gate/src/lib.rs)
- [chips-debts/src/lib.rs](chips-debts/src/lib.rs), with [debt.rs](chips-core/src/debt.rs)
- [chips-approvals/src/lib.rs](chips-approvals/src/lib.rs), with
  [approval.rs](chips-core/src/approval.rs)
- [chips-shown/src/lib.rs](chips-shown/src/lib.rs), from `HowShown` on, with
  [by_hand.rs](chips-core/src/by_hand.rs)

**The questions:**

1. **A waiver is the one way around a receipt.** In `compare_waiver`, write down each test before
   `Compared::Current`. Is a test missing that you want?
2. Is a waiver good on its last date? And on the day after? `is_past` compares two texts as bytes.
   Why is that correct for dates?
3. Who gives the date of today? What can that person do with it?
4. A gate question gives an `Answer` with three lists. Can a question take a finding of another one
   away? Look at `combine`.
5. Somebody gives the folder `chips.approvals` another name. What does the full gate say? Try some
   names, also `chips-approvals`.
6. In `ask` of the approvals, chips cannot read one test file. Follow that error to the end.
7. The approvals trust the finders of the tests. A finder never sees one test file, and somebody
   changes that file after the approval. Does the approval end, or does it stay good?
8. A debt has no signature. Who can move its due date, or delete it? What does the full gate say
   then? Compare your answer with [the ways around in day 19](../days/19-the-debt/README.md).
9. Receipts, waivers and approvals use one list of signers. Find each call of `check_signed`. Which
   purpose does it give, and which bytes? What can happen with a wrong purpose there?
10. Two gate questions get the tests from one `SharedTests`. One wrong test has one line. Can that
    line get lost? Look at `given` in `gate`, and at the order of the questions.

**The break:** in the function `gate` of `chips-full-gate`, delete the line with `unknown_names`.
Day 19.

## What you trust and do not read

These parts are not in this guide. A false yes can come from them too.

- **Two crates of other people.** `sha2` computes the fingerprints, and `ed25519-dalek` does the
  mathematics of the signature. They bring more crates with them. This command shows them all:

  ```powershell
  cargo tree -p chips-core
  ```

- **Rust itself**, and your system, when they read a file.
- **The finders of the tests**: `chips-tests`, `chips-rust-tests`, `chips-dotnet-tests` and
  `chips-python-tests`. Of the gates, only the full gate uses them. It needs the tests for the
  approvals and for the question of `chips.byhand`.
- **The other commands**, such as `chips save`, `chips verdicts` and `chips words`. No gate asks
  them. But `chips verify` gives a yes of its own, so read [verify.rs](chips/src/verify.rs) after
  part 2.
- **The list of signers.** chips cannot know who changed it. Keep it where not everyone can write.

## You found something

- **Can it make a false yes?** Then it is a security hole. Do not write it in an issue.
  [SECURITY.md](../SECURITY.md) says what to do.
- **Is it another mistake?** Make the smallest folder that shows it, and then a case. The case must
  be red before the repair and green after it. [CONTRIBUTING](../CONTRIBUTING.md) has the rules.
- **Is it a question that the code does not answer?** That is a finding too. A reader who must guess
  will guess wrong one day.

## The log

Write one line for each part that you read. "Nothing" is a good answer in the last column.

| Part | Commit | Reader | Date | What you found |
|---|---|---|---|---|

Is your commit older than the code of today? This shows what changed since. Put your commit in place
of `COMMIT`:

```powershell
git diff COMMIT -- crates Cargo.toml Cargo.lock
```

Read those lines, and add a line to the log.
