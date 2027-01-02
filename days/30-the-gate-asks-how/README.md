# Day 30: the gate asks how

It is the evening of the release. `chips full-gate` says yes, and Ana reads it to the others:

```text
RQ-back-door  ana
RQ-exit-sign  mia
RQ-fire-exit  ben
RQ-one-door  ana
```

"Mia, you signed for the exit sign," she says. "How did you look at it?"

"I signed what Ben told me," says Mia.

"I told you that the tests are green," says Ben. "I thought that you read the sign."

`chips shown` names the exit sign. But nobody started that command today. The release asks only the
full gate, and the full gate did not ask how.

**Your task**

`chips full-gate <folder> <build> <signers> <today>` gets one more question: how is each requirement
shown? It is the question of day 29, with the same two good answers: a test with its tag, or a file
by hand in `chips.byhand`.

**When does it start?** It starts when `<folder>` has a folder `chips.byhand`. An empty folder
counts too. So does one in which each name starts with a dot. When `<folder>` has nothing with the
name `chips.byhand`, also not with capitals, each answer stays as it is today, byte for byte.

**Yes:** each file by hand gives one more line, after all other lines of its requirement:

```text
RQ-back-door  ana
RQ-exit-sign  mia
RQ-exit-sign  by hand: Mia reads the sign on the first Monday of each month
RQ-fire-exit  ben
RQ-one-door  ana
```

After `by hand: ` comes the text of the line `how`, as it is. The tests give no lines here, because
a yes would be too long. `chips shown` has them.

A requirement can have more lines. They come in this order: the receipt or the waiver, the debt, the
approval, and then the file by hand. Here the exit sign has all four:

```text
RQ-exit-sign  mia  waiver until 2027-03-31: the new lamp comes in March
RQ-exit-sign  debt until 2027-06-30: the sign also glows when the power is off
RQ-exit-sign  approved by ana
RQ-exit-sign  by hand: Mia reads the sign on the first Monday of each month
```

**No:** a requirement with neither a test nor a file by hand is a finding. Its line comes after all
other findings of the same requirement, and it is exactly the line of `chips shown`:

```text
RQ-exit-sign: shown: no test has its tag, and no file in chips.byhand says how to show it
```

A receipt does not help here, and a waiver, a debt or an approval does not help either. They answer
other questions. And a file by hand is no receipt, so that question stays too.

**When there is no answer**

With the folder, chips also refuses each unclear test and each wrong file by hand, as `chips shown`
does. Then it ends with 3. The lines come in this order:

1. the lock, the waivers and the debts
2. the folder `chips.approvals`
3. the tests
4. the folder `chips.byhand`
5. the folders that your build does not know, `<build>` and `<signers>`

- Inside the groups 3 and 4, the order and the start of each line are those of day 29. The reasons
  are your own.
- **All groups are there.** `chips shown` stops at the tests when one of them is wrong. The full
  gate does not stop there, and it names the wrong files by hand too.
- **Each test has one line.** The approvals need the tests too. With both folders, one wrong test is
  still one line.
- A link, a file, or a name such as `Chips.byhand` is wrong, as on day 29. But it starts the
  question, so chips also reads the tests.
- When `chips find` has no list, its lines are the only ones, as before.

**What do the other commands do with the folder?**

| Command | With a folder `chips.byhand` |
|---|---|
| `chips full-gate` | It asks the new question. |
| `chips shown` | It asks the same question, also with no folder. |
| `chips gate`, `chips gate-with-waivers` | They do not look at it, also when a file in it is wrong. |
| `chips chain`, `chips check-run` | They do not look at it. They are about receipts. |
| `chips approval` | It does not look at it. The approval is for the requirement and its tests. |
| `chips lost` | It does not look at it. A file by hand that is gone has no line. |

**Is there an easy way to be wrong?**

Ask for the files in the folder, and not for the folder. Then an empty folder asks nothing, and the
gate says yes. Who sees that?

**If you write in Rust**

- The new question is a second gate question like the one for the approvals. Put it in the crate of
  day 29, `chips-shown`, next to the command. Let both use one function that says how each
  requirement is shown. It needs to know only if a requirement has a test. Then the words of the
  finding are in one place too.
- The crate of day 10 reads a folder with one file for each requirement, and it says if the folder
  is there. The gate questions of days 19 and 20 show how to use it.
- **chips opens each file one time.** The approvals read the tests already. So two gate questions
  need the same result: the tests of all languages together, as the approvals use them. Make a type
  that reads the tests when somebody asks it first, and keeps the result. Make one of it in
  `main.rs`, and give it to both. `std::cell::OnceCell` of Rust can hold such a result.
- **One line for each test.** Both gate questions then give the same line for a wrong test. In the
  full gate, leave out a line of a gate question when an earlier gate question gave the same line.
  Do this only for the lines of gate questions. The lines for the lock, `<build>` and `<signers>`
  stay as they are.
- In the list in `main.rs`, put the new gate question after the approvals. Then the order of the
  lines is right. The new question gives the lines for the tests first, and then those for its own
  folder. The approvals do it the other way around. Look at the five groups.
- Change no answer of an older day. Run the cases of all days.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`.
Start these commands in the folder of the repository, in Git Bash on Windows. In this case, each
requirement has a receipt, and nobody asks how:

```sh
mkdir -p target
rm -rf target/asks
cp -r days/30-the-gate-asks-how/cases/no-folder-a-yes/files target/asks
cd target/asks
chips full-gate . app signers 2027-03-01
```

The answer is the yes of this evening. Now turn the question on, with an empty folder:

```sh
mkdir chips.byhand
chips full-gate . app signers 2027-03-01
chips shown .
chips gate . app signers
```

The full gate says no, and it has the same line as `chips shown`. The gate of day 13 still says yes.

`grep` can look for each id in the folders of the tests. `comm -23` then prints each id of the list
that `grep` did not find:

```sh
export LC_ALL=C
comm -23 <(ls docs/epics/house/requirements | sed 's/\.md$//' | sort) <(grep -rahoE 'RQ-[a-z0-9-]+' features src test tests crates chips.byhand 2> /dev/null | sort -u)
unset LC_ALL
```

It names the exit sign too. Now write who looks, and ask again:

```sh
printf 'by-hand: 1\nrequirement: RQ-exit-sign\nhow: %s\n' 'Mia reads the sign on the first Monday of each month' > chips.byhand/RQ-exit-sign.txt
chips full-gate . app signers 2027-03-01
```

The answer is a yes, and the last line of the exit sign has this text. `sed` prints the same text
with no chips:

```sh
sed -n 's/^how: /RQ-exit-sign  by hand: /p' chips.byhand/RQ-exit-sign.txt
cd ../..
```

Some things have no case, so check them yourself:

- How often chips opens a file. Make the folder `chips.approvals` too, so that two gate questions
  need the tests. On Linux, `strace -f -e trace=openat chips full-gate . app signers 2027-03-01`
  shows a line for each open. Each test file has one line.
- A test file or a file by hand that chips has no permission to read: there is no answer, and chips
  ends with 3.
- The reason in a line of the groups 1 to 5. A case looks only at the start of the line.

## New today: a new question for old users

Many people use the full gate already. Each of them has a script that says yes or no today. A new
question is good for the people who want it. For the others, it is a release that stops with no
warning.

So the question waits until somebody makes the folder. Each older repository gets its older answer,
and some cases show that.

**How does your team start?** An older repository can have many requirements with neither, so the
first answer can be a long no. Do not start on the evening of a release:

1. Use a chips with this question in each place where your full gate runs. An older one does not
   know the folder, and it ends with 3.
2. Start `chips shown .` with no folder. It gives the same list as the gate, it needs no receipt,
   and it stops nobody.
3. Work on a branch in Git. For each line, write a test, write a file by hand, or decide that this
   promise must go. The first file by hand makes the folder. So the full gate asks about each
   requirement on this branch from then on.
4. When `chips shown .` says yes, ask the full gate on this branch too. A new test can end an
   approval. A promise that is gone leaves its receipt behind, and then there is no answer. Merge
   the branch when both commands say yes.

Does each requirement have a test, and is there no file by hand? Then make the folder with an empty
file `.keep` in it, because Git does not keep an empty folder.

**What a yes does not say**

- **That Mia read the sign this month.** The file says what she does, and not that she did it. The
  receipt is the record of that, and a person signs it. So ask her before you take the yes.
- **That the same person did it.** The file can say Mia, and Ben signed the receipt. chips shows
  both lines, and does not compare the names.
- **That a test ran.** A tag is enough, as on day 29. For tests in Gherkin, `chips check-run`
  compares the receipts with a report.
- **That the file is still right.** A new text of the requirement ends its receipt and its approval.
  It does not end the file by hand, so read the file again. It is the same the other way around: new
  words after `how:` end no receipt. So the yes can show new words next to a signature for the old
  ones.
- **That the words are good.** `how: x` gives a yes too.

**Ways around it.** A person can delete the folder, or give it a name such as `chips.old-byhand`.
Then the full gate asks no more. The lines with `by hand` are gone from the yes, if there were any.
When the folder had only the file `.keep`, the yes does not change at all. So look at each change in
this folder in the review.

**What about chips itself?** The repository chips has no folder `chips.byhand`, so its full gate
does not ask this question.

**The idea behind it:** [monotonic](../../docs/concepts/monotonic.md)

**Requirements of this day**

- [The Full Gate Agrees With
  Shown](../../docs/epics/shown/requirements/RQ-gate-shown-agrees-with-shown.md)
- [A Yes Shows Each File by Hand](../../docs/epics/shown/requirements/RQ-gate-shown-is-in-a-yes.md)
- [Only the Full Gate Asks
  How](../../docs/epics/shown/requirements/RQ-gate-shown-is-only-in-the-full-gate.md)
- [A Requirement With Neither Is a
  Finding](../../docs/epics/shown/requirements/RQ-gate-shown-names-each-requirement-with-neither.md)
- [Unclear Tests and Files by Hand Mean No
  Answer](../../docs/epics/shown/requirements/RQ-gate-shown-needs-clear-files.md)
- [The Full Gate Still Opens Each File One
  Time](../../docs/epics/shown/requirements/RQ-gate-shown-opens-each-file-one-time.md)
- [The Folder Starts the
  Question](../../docs/epics/shown/requirements/RQ-gate-shown-starts-with-the-folder.md)

**Decisions of this day**

- [Gate Questions Share the
  Tests](../../docs/epics/shown/decisions/DD-gate-questions-share-the-tests.md)
- [The Folder Turns This Question
  On](../../docs/epics/shown/decisions/DD-gate-shown-starts-with-the-folder.md)
- [A Waiver or a Debt Does Not Say
  How](../../docs/epics/shown/decisions/DD-gate-shown-takes-no-waiver.md)
- [A Yes Does Not List the
  Tests](../../docs/epics/shown/decisions/DD-gate-shown-yes-has-no-tests.md)
