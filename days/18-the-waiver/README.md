# Day 18: the waiver

The program for the doors must go out today. The gate says no, because one requirement has no
receipt: the lamp above the fire exit. The new lamp comes in March.

"We know that," says the boss. "The old lamp works. We can wait until March."

Ana does not want to stop the release. But she also does not want to delete the requirement, or to
turn off the gate. In April, nobody would remember the lamp.

So she asks the boss to write that sentence down, with a last date, and to sign it.

**Your task**

- `chips gate-with-waivers <folder> <build> <signers> <today>` is a second gate. It says yes when
  each requirement has a current receipt, **or a current waiver**. `chips gate` of day 13 does not
  change.
- A **waiver** is a file with these five lines. Its path is `chips.waivers/<id>.txt` in `<folder>`:

  ```text
  waiver: 1
  requirement: RQ-fire-exit
  requirement-sha256: <the fingerprint of the requirement>
  reason: the new lamp comes in March
  last-date: 2027-03-31
  ```

- The reason has the limits that the title of a requirement has, since day 4. So it cannot be empty,
  and it cannot start with `-` or `[`.
- A person signs it for the purpose `chips-waiver`. The signature is next to it, in
  `chips.waivers/<id>.txt.sig`.
- A waiver is current when three points agree. The **requirement** still has this fingerprint. A
  person in `<signers>` **signed** the waiver. And the **last date** is not past: on that date
  itself, the waiver still counts.
- `<today>` is a date such as `2027-03-01`. chips never asks the clock of the computer.
- **Yes:** chips prints one line for each requirement and ends with 0. For a receipt, it is the line
  of day 13. For a waiver, it also shows the last date and the reason:

  ```text
  RQ-back-door  ben@example.com
  RQ-fire-exit  ana  waiver until 2027-03-31: the new lamp comes in March
  RQ-one-door  ana
  ```

- **No:** it ends with 1, and standard output stays empty. For each requirement with no current
  receipt and no current waiver, standard error has the lines of day 13. When there is a waiver, a
  line for each of its points that does not agree comes after them:

  ```text
  RQ-fire-exit: receipt: there is no receipt in the lock
  RQ-fire-exit: waiver-requirement: this is not the requirement of the waiver
  RQ-fire-exit: waiver-signature: there is no signature next to the waiver
  RQ-fire-exit: waiver-last-date: the last date was 2027-03-31
  ```

- When a requirement has a current receipt, chips does not name its waiver, also when the last date
  of that waiver is past.

**What is a date?**

Four digits for the year, two for the month and two for the day, with `-` between them. The date
must be in the calendar: there is no `2027-02-29`, but there is a `2028-02-29`. [A Date Is in the
Calendar](../../docs/epics/waiver/requirements/RQ-date-is-in-the-calendar.md) has the rule for each
year.

**When there is no answer**

- **First the command line.** With another number of words, chips ends with 2 and standard error
  shows `chips gate-with-waivers <folder> <build> <signers> <today>`. When `<today>` is no date,
  chips also ends with 2, and standard error has one line that starts with `today: `.
  `chips gate-with-waivers --help` shows the usage and ends with 0.
- **Then the documents,** as on day 13.
- **Then all the other files, before the first finding.** chips refuses each file that `chips gate`
  refuses. For `chips.waivers`, the rules are those of the lock on day 10, with a waiver in place of
  a receipt. So a waiver for a requirement that is gone is wrong, and so is a signature with no
  waiver.
- A waiver with another form is wrong too, also when its requirement has a current receipt. The line
  starts with `chips.waivers/<id>.txt:<line>: ` and names the first wrong line. A missing line has
  the number that it must have, and text after line 5 has the number 6.
- Some waivers have no wrong line: a file that is too large or not UTF-8, or a waiver for another
  id. Then the line starts with `chips.waivers/<id>.txt: `.
- When chips refuses one or more files, it ends with 3, with one line for each. First come the lines
  for the lock, then those for the waivers, then `<build>`, then `<signers>`.

When there is no folder `chips.waivers`, there are no waivers. That is no error.

**Is there an easy way to be wrong?**

Somebody takes a good signature of ana from a **receipt**, and puts it next to a waiver that they
wrote. Your program looks at the bytes that she signed, and at the purpose. Which of the two stops
this person?

Now ana signs the bytes of the waiver, but for the purpose `chips-receipt`. Which one stops this?

And what does your program say on 2027-03-31? And on 2027-04-01?

**If you write in Rust**

This is a plugin in a crate of its own, `chips-waivers`, and most of its code is there already. The
gate of day 13 knows when a receipt is current. The lock of day 10 knows how to read a folder with
files and signatures. The core knows a line with a name and a value. Do not copy them. Cut the code
that compares one receipt with the files of today out of the gate, and make it public. And let the
code that reads the lock take the name of the folder, and the function that reads one file. The
answers of days 10 and 13 must not change.

Use no crate for dates.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash. You need the files of days 7,
10 and 13, and `my_key` is the key of day 3:

```sh
id=RQ-one-door
waiver=chips.waivers/$id.txt
mkdir -p chips.waivers
printf 'waiver: 1\nrequirement: %s\nrequirement-sha256: %s\nreason: %s\nlast-date: %s\n' $id \
  "$(sha256sum < docs/requirements/$id.md | cut -c 1-64)" 'the new lamp comes in March' 2027-03-31 > $waiver
ssh-keygen -Y sign -f my_key -n chips-waiver $waiver
echo 'a new program' > new-app
chips gate . new-app signers
chips gate-with-waivers . new-app signers 2027-03-31
chips gate-with-waivers . new-app signers 2027-04-01
```

The first answer is a no, because the receipt is for another build. The second one is a yes with the
waiver, and the third one is a no again. This asks `ssh-keygen` about the signature, with no chips:

```sh
ssh-keygen -Y verify -f signers -I ana -n chips-waiver -s $waiver.sig < $waiver
```

The cases for links, pipes, a full disk and some strange names run only on Linux. No case shows how
often chips opens a file, how much memory it needs, or that it does not ask the clock. So check them
yourself.

## New today: when you accept a risk

**Write a reason that helps later.** "Not tested" is no reason: the gate says that already. Write
why you can wait, and what will end the waiting.

**Choose a near last date.** A waiver is for each build that you make until then. chips also takes
`9999-12-31`, so look at the date before you sign. When the date is past, the waiver does not count,
and somebody must think again. That is what you want.

**Do not only move the date.** chips does not count how often you sign the same waiver with a new
date. The third time, stop. Then change the requirement, or do the work.

**Look at what ends soon.** Give a date of next month as `<today>`. When the gate says no, it names
each waiver that it needs and that is past on that date.

**Know what a waiver does not stop.** It also helps when the test said `fail`: chips only sees that
there is no current receipt. Each person in the list of signers can sign one, also for their own
work. An old date as `<today>` makes an old waiver count again, so look at the command in the log.
And when you delete a waiver, somebody can put the same file back, and it counts until its last
date.

**Say which gate you use.** The script of your release has the word `gate` or the word
`gate-with-waivers` in it. For some things, such as the brakes of a car, only the first one is
right.

**New words:** [waiver](../../docs/dictionary/waiver.md)

**The idea behind it:** [hidden input](../../docs/concepts/hidden-input.md)

**Requirements of this day**

- [A Date Is in the Calendar](../../docs/epics/waiver/requirements/RQ-date-is-in-the-calendar.md)
- [The Answer Comes From the Files and
  Today](../../docs/epics/waiver/requirements/RQ-waived-gate-answer-comes-from-files-and-today.md)
- [The Gate With Waivers Has No Answer for Unclear
  Files](../../docs/epics/waiver/requirements/RQ-waived-gate-has-no-answer-for-unclear-files.md)
- [The Gate With Waivers Names Each
  Finding](../../docs/epics/waiver/requirements/RQ-waived-gate-names-each-finding.md)
- [The Gate With Waivers Needs a Receipt or a
  Waiver](../../docs/epics/waiver/requirements/RQ-waived-gate-needs-a-receipt-or-a-waiver.md)
- [A Yes Shows Each
  Waiver](../../docs/epics/waiver/requirements/RQ-waived-gate-shows-each-waiver.md)
- [The Gate With Waivers Takes Four
  Words](../../docs/epics/waiver/requirements/RQ-waived-gate-takes-four-words.md)
- [Common Tools Agree With a
  Waiver](../../docs/epics/waiver/requirements/RQ-waiver-agrees-with-common-tools.md)
- [A Waiver Ends](../../docs/epics/waiver/requirements/RQ-waiver-ends.md)
- [A Waiver Has One Form](../../docs/epics/waiver/requirements/RQ-waiver-has-one-form.md)
- [Waivers Have Their Own
  Folder](../../docs/epics/waiver/requirements/RQ-waivers-have-their-own-folder.md)

**Decisions of this day**

- [Today Is a Word on the Command Line](../../docs/epics/waiver/decisions/DD-today-is-a-word.md)
- [A Waiver Does Not Change the
  Gate](../../docs/epics/waiver/decisions/DD-waiver-does-not-change-the-gate.md)
- [A Waiver Has Its Own Purpose](../../docs/epics/waiver/decisions/DD-waiver-has-its-own-purpose.md)
- [A Waiver Is for Each Build](../../docs/epics/waiver/decisions/DD-waiver-is-for-each-build.md)
