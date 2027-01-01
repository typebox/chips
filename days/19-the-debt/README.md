# Day 19: the debt

The promise was: "The fire exit opens from the inside and from the outside." The inside works. The
outside needs a new lock, and that comes in June.

A waiver does not fit here. A waiver keeps the promise, and says: "We cannot show it now, and we
accept that." But Ana knows that the promise is not true. So she is honest, and makes the
requirement smaller: "The fire exit opens from the inside." That is true. It has a receipt, and the
gate says yes.

And now everybody forgets the outside.

So before she changes the words, she writes down what the team still owes, and when it is due.

**Your task**

- A **debt** is a file with these four lines. Its path is `chips.debts/<id>.txt` in `<folder>`:

  ```text
  debt: 1
  requirement: RQ-fire-exit
  owed: the door also opens from the outside
  due-date: 2027-06-30
  ```

- Nobody signs a debt, and it has no fingerprint. A change of the requirement does not end it.
- `chips full-gate <folder> <build> <signers> <today>` asks for everything before a release. It says
  yes when `chips gate-with-waivers` says yes, **and no debt is past its due date**. The two older
  gates do not change, and they do not look at debts.
- **Yes:** chips prints the lines of day 18 and ends with 0. For a requirement with a debt, one more
  line comes directly after its line:

  ```text
  RQ-back-door  ben@example.com
  RQ-fire-exit  ana
  RQ-fire-exit  debt until 2027-06-30: the door also opens from the outside
  RQ-one-door  ana
  ```

- **No:** it ends with 1, and standard output stays empty. For each requirement, standard error has
  the lines of day 18 first, and then a line when its debt is past the due date:

  ```text
  RQ-fire-exit: receipt: there is no receipt in the lock
  RQ-fire-exit: debt: due on 2027-06-30: the door also opens from the outside
  ```

- The words of a reason are your own. But the reason for a late debt has the due date and what is
  owed.
- On the due date itself, a debt does not stop the gate. A waiver for the same requirement does not
  help a late debt.

**When there is no answer**

- **First the command line,** as on day 18: another number of words, or a `<today>` that is no date,
  ends with 2. `chips full-gate --help` shows the usage and ends with 0.
- **Then the documents,** and then all the other files, before the first finding. chips refuses each
  file that `chips gate-with-waivers` refuses.
- For `chips.debts`, the rules are those of the lock on day 10, with a debt in place of a receipt.
  But there are no signatures, so each `.txt.sig` is wrong there. A debt for a requirement that is
  gone is wrong too: somebody must say if the team still owes it.
- A debt with another form is wrong. What is owed has the limits of a title since day 4: it is not
  empty, and it cannot start with `-` or `[`. The line on standard error has the form of day 18,
  with the number of the first wrong line. As for a waiver, there is no number for a debt that is
  larger than 1 MiB, that is not UTF-8, or that is for another id.
- **A folder that your build does not know** is wrong: read the next part.
- When chips refuses one or more of them, it ends with 3, with one line for each. First come the
  lines for the lock, then those for the waivers, the debts, the folders that it does not know,
  `<build>` and `<signers>`.

**What if a part is missing?**

Anybody can make a build of chips and leave something out. Somebody leaves the debts out of their
build. In the repository is a debt that is three months late. What does this full gate say?

It must not say yes. So the full gate looks at the names in `<folder>`. It refuses each folder and
each link with a name such as `chips.approvals`: `chips.` and then only the letters `a` to `z`,
small or capital. It takes only the names that a part of the build knows. Your build knows
`chips.lock`, `chips.waivers` and `chips.debts`. A build with no debts knows only the first two, and
it refuses `chips.debts`. [The
requirement](../../docs/epics/debt/requirements/RQ-full-gate-refuses-a-folder-it-does-not-know.md)
has the exact rule, also for capitals.

**If you write in Rust**

The **hook** is the place where your own code joins chips: the trait `Plugin` in the crate
`chips-plugin`. Today the hook grows. Until now, a plugin adds a command. Add a second trait for a
**gate question**. It has the name of its folder, which is `chips.` and then only small letters. And
it has one function that gets `<folder>`, the ids of the requirements and the date of today. It
gives back three things: the lines for the unclear files, the findings, and the lines for a yes. A
finding and a line for a yes are each an id and the text after it, and the full gate puts the line
together. A finding with an id that is not in the list must still give a no.

The debt is a crate of its own, `chips-debts`, with the first gate question. It has no command. The
full gate is a crate of its own too, `chips-full-gate`. It gets the list of gate questions from the
build, in `main.rs`. It does not depend on `chips-debts`.

[Gate Questions Only Add](../../docs/epics/debt/decisions/DD-gate-questions-only-add.md) says what a
gate question cannot do. Let the types make sure that it can remove no finding.

You need the code of day 18 again. Cut its gate in two parts, so that the lines for the debts can
come between those for the waivers and `<build>`. Let the code that reads a folder also read one
with no signatures. And use one function for "this date is past", so that a waiver and a debt can
never differ.

No case can show a build with a part left out. So write unit tests for the full gate: one with an
empty list of gate questions, and one with a finding for an id that is not in the list.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash. You need the files of days 3,
6, 7, 10 and 13. Run the commands of those days first, in this order:

```sh
mkdir -p chips.debts
printf 'debt: 1\nrequirement: RQ-one-door\nowed: %s\ndue-date: %s\n' 'the door also opens from the outside' 2027-06-30 > chips.debts/RQ-one-door.txt
chips full-gate . app signers 2027-06-30
chips full-gate . app signers 2027-07-01
chips gate . app signers
mkdir chips.approvals
chips full-gate . app signers 2027-06-30
rmdir chips.approvals
```

The first answer is a yes with the debt in it, and the second one is a no. The older gate still says
yes, because it does not know debts. The full gate after `mkdir` gives no answer: your build does
not know that folder.

This asks for the late debts with no chips. It prints the name of each file with a due date before
the first of July:

```sh
awk -F ': ' '$1 == "due-date" && $2 < "2027-07-01" { print FILENAME }' chips.debts/*.txt
```

The cases for links, pipes, a full disk and some strange names run only on Linux. No case shows how
often chips opens a file, how much memory it needs, or that it does not ask the clock. So check them
yourself.

## New today: when you ship less

**Waiver or debt?** Ask one question: do the words of the requirement stay as they are? With a
waiver, they stay, and for some time there is no current receipt. With a debt, you made the promise
smaller, and you write down the rest.

**Change the requirement, and write the debt, in one commit.** The requirement says what is true
today. The debt says what you still owe. Then nobody can read the new words and think that this was
always the promise.

**Write what a user does not get.** "Refactor the lock code" is not a debt to a user. "The door does
not open from the outside" is one.

**Pay it, and delete it.** When the work is done, put the old words back in the requirement. Make a
new receipt, and delete the debt. Git keeps the history.

**A new date is a new promise.** You can move the due date, and chips does not stop you. So look at
each change in the folder `chips.debts` in the review.

**Ways around the full gate.** A person can write a due date in the year 9999, or give an old date
as `<today>`. They can also give a debt or its folder another name, such as `.RQ-fire-exit.txt` or
`chips.old-debts`. chips cannot know why. So the script of the release gives the date, and a person
looks at each new name that starts with `chips.`.

**New words:** [debt](../../docs/dictionary/debt.md), [gate
question](../../docs/dictionary/gate-question.md)

**The idea behind it:** [closed by default](../../docs/concepts/closed-by-default.md)

**Requirements of this day**

- [A Debt Has One Form](../../docs/epics/debt/requirements/RQ-debt-has-one-form.md)
- [A Debt Stops the Full Gate After Its Due
  Date](../../docs/epics/debt/requirements/RQ-debt-stops-after-its-due-date.md)
- [Debts Have Their Own
  Folder](../../docs/epics/debt/requirements/RQ-debts-have-their-own-folder.md)
- [The Full Gate Asks Only the Files and
  Today](../../docs/epics/debt/requirements/RQ-full-gate-answer-comes-from-files-and-today.md)
- [The Full Gate Asks
  Everything](../../docs/epics/debt/requirements/RQ-full-gate-asks-everything.md)
- [The Full Gate Has No Answer for Unclear
  Files](../../docs/epics/debt/requirements/RQ-full-gate-has-no-answer-for-unclear-files.md)
- [The Full Gate Names Each
  Finding](../../docs/epics/debt/requirements/RQ-full-gate-names-each-finding.md)
- [The Full Gate Refuses a Folder It Does Not
  Know](../../docs/epics/debt/requirements/RQ-full-gate-refuses-a-folder-it-does-not-know.md)
- [A Yes Shows Each Debt](../../docs/epics/debt/requirements/RQ-full-gate-shows-each-debt.md)
- [The Full Gate Takes Four
  Words](../../docs/epics/debt/requirements/RQ-full-gate-takes-four-words.md)

**Decisions of this day**

- [A Debt Does Not Change the Older
  Gates](../../docs/epics/debt/decisions/DD-debt-does-not-change-the-older-gates.md)
- [A Debt Needs No Signature](../../docs/epics/debt/decisions/DD-debt-needs-no-signature.md)
- [Gate Questions Only Add](../../docs/epics/debt/decisions/DD-gate-questions-only-add.md)
