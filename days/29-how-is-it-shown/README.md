# Day 29: how is it shown?

The list of the tests is green, and Ben wants to go home. Mia reads the list of the requirements
next to it.

"The sign at the fire exit has no test," she says. "Did somebody forget it?"

"No program can read a sign on a wall," says Ben. "Ana looks at it each month."

Ana looks up. "I thought that you do that."

**Your task**

`chips shown <folder>` asks one question about each requirement: how is it shown? Two answers are
good, and a requirement can have both:

- **A test.** A test in Gherkin, Rust, C# or Python has the tag of the requirement. The commands of
  days 11, 15, 16 and 17 find these tests already.
- **A file by hand.** A person wrote down how to show the requirement without a test. Its path is
  `chips.byhand/<id>.txt` in `<folder>`, and it has these three lines:

  ```text
  by-hand: 1
  requirement: RQ-exit-sign
  how: Mia reads the sign on the first Monday of each month
  ```

**Yes:** each requirement has one or the other. chips ends with 0 and prints each way, in the order
of the ids:

```text
RQ-back-door  crates/door/src/lib.rs:3
RQ-exit-sign  by hand: Mia reads the sign on the first Monday of each month
RQ-fire-exit  features/house.feature:4
RQ-fire-exit  crates/door/src/lib.rs:6
RQ-one-door  tests/DoorTests.cs:5
```

For one requirement, first come its tests: Gherkin, then Rust, then C#, then Python. Each line is
the line of the older command, with no change. So `features` comes before `crates` here. After the
tests comes the file by hand, with the text after `how: ` as it is.

**No:** one or more requirements have neither. chips ends with 1, and standard output stays empty.
Standard error has exactly this line for each of them, in the order of the ids:

```text
RQ-exit-sign: shown: no test has its tag, and no file in chips.byhand says how to show it
```

**The steps**

There is one word after `shown`. If not, chips ends with 2, and standard error shows
`chips shown <folder>`. Only `chips shown --help` is different: it shows the usage on standard
output and ends with 0.

Then there are three steps. chips stops at the first one that goes wrong, and ends with 3:

1. `chips find <folder>` has a list. If not, its lines are the only ones.
2. None of the four commands refuses a file or a folder. If one does, the lines are those that
   `chips approval` has for the tests. That is a rule of day 20: the lines of all four commands, one
   command after the other. When two commands refuse one path, only the first line stays. And when
   nobody refuses a file, chips refuses a file with a test that has a `\` in its path.
3. `chips.byhand` is clear. Its rules are those of `chips.debts` on day 19, with a file by hand in
   place of a debt. Each line starts with the path, such as `chips.byhand/RQ-exit-sign.txt: `. A
   line about the folder of these files starts with its name, such as `chips.byhand: ` or
   `Chips.byhand: `.

So a wrong file comes before each no. chips names no requirement with neither when it could not read
all files.

**When is a file by hand wrong?**

- It has another form. Then the line has the number of the first wrong line, as for a debt. Text
  after the third line has the number 4. The text after `how: ` has the limits of `owed` in a debt.
- It is larger than 1 MiB, is not UTF-8, or is for another id than that of its name. Then there is
  no number.
- It is for a requirement that is not in the list. Did somebody delete the requirement? Then delete
  this file too. chips does not open it, so its line has no number.
- It has another name than `<id>.txt`. Nobody signs a file by hand, so each `.txt.sig` is wrong too.

No folder `chips.byhand` is no mistake. Then there is no file by hand.

**Is there an easy way to be wrong?**

Look for the id in the text. `RQ-door` is also in the text `RQ-door-sign`. What does your program
say about the door when only the sign has a test?

**If you write in Rust**

This day is a crate of its own, `chips-shown`. Most of the work is in the build already:

- `main.rs` has the list of the four parts that find tests. `chips-approvals` asks each of them, and
  knows what to do when they refuse a file. But it puts the tests of all languages in the order of
  their paths. Cut its function in two: the first half gives one list for each language, and refuses
  each file that step 2 refuses. Then `chips shown` needs only the first half, and the approvals use
  both.
- `chips-lock` reads a folder with one file for each requirement. `chips-debts` shows how to use it.
- `chips-core` reads the lines of a debt. Put the reader for a file by hand next to it.
- Change no answer of an older day.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`.
Start these commands in the folder of the repository, in Git Bash on Windows. In this case, nobody
wrote how to show the sign:

```sh
mkdir -p target
rm -rf target/shown
cp -r days/29-how-is-it-shown/cases/the-sign-has-neither/files target/shown
cd target/shown
chips shown .
```

`grep` can look for each id in the folders of the tests. `comm -23` then prints each id of the list
that `grep` did not find:

```sh
export LC_ALL=C
comm -23 <(chips find . | cut -d ' ' -f 1) <(grep -rahoE 'RQ-[a-z0-9-]+' features src test tests crates chips.byhand 2> /dev/null | sort -u)
unset LC_ALL
```

Both name the sign. But `grep` also finds an id in a comment, and that is no tag. So chips can name
more than `grep`, and never less.

Now write the file, and ask again:

```sh
mkdir chips.byhand
printf 'by-hand: 1\nrequirement: RQ-exit-sign\nhow: %s\n' 'Mia reads the sign on the first Monday of each month' > chips.byhand/RQ-exit-sign.txt
chips shown .
cd ../..
```

Some things have no case, so check them yourself:

- How often chips opens a file. On Linux, go to the folder `target/shown`. There
  `strace -f -e trace=openat chips shown .` shows a line for each open. Count the lines with the
  name of each file. Each requirement, each test file and each file by hand has one line.
- A test file or a file by hand that chips has no permission to read: there is no answer, and chips
  ends with 3. A receipt that it cannot read changes nothing.
- The reason in a message of step 1, 2 or 3. A case looks only at the start of the line.

## New today: write down what no test does

Some promises are not in the program. A sign is on a wall, a contract is on paper, and a person must
read a text to know if it is clear. That is fine. But then the work has no list, and each person
thinks that another one does it.

**Write who, what and how often.** "Mia reads the sign on the first Monday of each month" is good.
Another person can do it when Mia is away. "We look at it" is not good, and chips takes it all the
same.

**Can a test show it?** Then write the test, and not the file. A file by hand is work for a person,
each time again. A test is work one time.

**Do your tests have another language, such as JavaScript?** chips does not find them. Then a file
by hand can name them: `how: the test tests/door.test.js opens the door`.

**Who looks at the file?** Each new file in `chips.byhand` takes a question away. So look at it in
the review, as you look at a new test. Delete it when a test shows the full promise.

**Do you use Git on Windows?** Git can change the end of each line, and then chips refuses the file.
As on day 10, put this line in the file `.gitattributes`:

```text
chips.byhand/** text eol=lf
```

**What about chips itself?** Start `chips shown .` in the main folder of the repository chips. The
answer is no, with a line for almost each requirement. The cases show most of them, and each case
names its requirements in the file `proves`. But chips does not read that file, and nobody wrote a
file by hand.

**What a yes does not say**

- **That a test ran, or that it passed.** chips reads only the tag. `chips check-run` compares the
  receipts with a report.
- **That the test fits the requirement.** A test can have the tag and look at the wrong door. The
  audit of day 25 asks an AI model about that.
- **That somebody did what the file says.** It is a plan. No signature is on it, and no date. The
  receipt is what a person signs, and the gate still asks for it.
- **That the file is still right.** When the words of the requirement change, its receipt is old.
  The file by hand is not, so read it again.
- **That the list is full.** A requirement that somebody deleted has no line. `chips lost` of day 28
  finds it.
- **That the words in the file are good.** `how: x` gives a yes too. chips compares forms, and a
  person reads words.

**The gates do not change today.** No gate starts this command, and no gate takes a file by hand in
place of a receipt.

But the full gate looks at the names of the folders. The full gate of today does not know
`chips.byhand`. So it ends with 3 when that folder is there, and gives no answer. That is right: [a
gate must not say yes past a question that it does not
know](../../docs/epics/debt/requirements/RQ-full-gate-refuses-a-folder-it-does-not-know.md). Do you
use the full gate before a release? Then wait with this folder until the full gate knows it. That is
for a later day.

**New words:** [by hand](../../docs/dictionary/by-hand.md), [shown](../../docs/dictionary/shown.md)

**The idea behind it:** [set union](../../docs/concepts/set-union.md)

**Requirements of this day**

- [The Older Commands Agree With
  Shown](../../docs/epics/shown/requirements/RQ-shown-agrees-with-the-older-commands.md)
- [The Answer of Shown Comes Only From the
  Files](../../docs/epics/shown/requirements/RQ-shown-answer-comes-from-the-files.md)
- [A File by Hand Has One
  Form](../../docs/epics/shown/requirements/RQ-shown-file-by-hand-has-one-form.md)
- [Files by Hand Have Their Own
  Folder](../../docs/epics/shown/requirements/RQ-shown-files-by-hand-have-their-own-folder.md)
- [Shown Names Each Requirement With
  Neither](../../docs/epics/shown/requirements/RQ-shown-names-each-requirement-with-neither.md)
- [Shown Names Each Test and Each File by
  Hand](../../docs/epics/shown/requirements/RQ-shown-names-each-test-and-file-by-hand.md)
- [Shown Needs Clear Files](../../docs/epics/shown/requirements/RQ-shown-needs-clear-files.md)
- [Shown Opens Each File One
  Time](../../docs/epics/shown/requirements/RQ-shown-opens-each-file-one-time.md)
- [Shown Takes One Folder](../../docs/epics/shown/requirements/RQ-shown-takes-one-folder.md)

**Decisions of this day**

- [Shown Believes the Tag](../../docs/epics/shown/decisions/DD-shown-believes-the-tag.md)
- [A File by Hand Needs No Signature and No
  Date](../../docs/epics/shown/decisions/DD-shown-file-by-hand-needs-no-signature.md)
- [The Name of the Folder Has Only
  Letters](../../docs/epics/shown/decisions/DD-shown-folder-name-has-only-letters.md)
- [Shown Takes a Test and a File
  Together](../../docs/epics/shown/decisions/DD-shown-takes-a-test-and-a-file.md)
- [The Words by Hand Are Not in the
  Requirement](../../docs/epics/shown/decisions/DD-shown-words-are-not-in-the-requirement.md)
