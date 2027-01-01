# Day 10: the lock

The list of day 9 has 200 requirements, and Ana tests them. By Friday, she has 80 receipts: some in
her downloads, one in a mail, three with the name `receipt(2).txt`. Ben has 60 more.

They put them all in one big file. On Monday, Ana adds a receipt and Ben adds a receipt. Git stops
the merge, because both changed the last line. Ben repairs it by hand, in a hurry, and one receipt
loses its last lines. Nobody sees that until the day of the audit.

Today the receipts get a home: the **lock**. It is a folder with one file for each requirement. Two
people who save two receipts change two files, and Git merges them with no help.

**Your task**

- `chips save <folder> <receipt>` puts the receipt in the file `chips.lock/<id>.txt` in `<folder>`,
  byte for byte. `<id>` is the id in the receipt. It makes the folder when there is none, and it
  takes the place of an older receipt. Then it prints the path and ends with 0:

  ```text
  chips.lock/RQ-one-door.txt
  ```

- **A save with no change writes nothing.** When the file already has these bytes, chips does not
  touch it, and its date stays the same. chips answers yes, as for a new receipt.
- chips changes and deletes no other file. When it does not end with 0, it writes nothing. There is
  one exception: when chips cannot print the path after it writes the file, it ends with 3 and the
  file stays.
- **First the documents.** chips makes the list of day 9 for `<folder>`. When there is no list, it
  ends with 3 and gives the messages of `chips find`, and nothing more.
- **Then the full lock.** chips looks at each file in the lock before it writes. A name is
  `<id>.txt` or `<id>.txt.sig`, and `<id>` must be in the list. A name of any other form is an
  error, and a folder is an error too.
- Each `<id>.txt` must be a receipt as on day 7, for this `<id>`. You have a reader for it.
- `<id>.txt.sig` is the signature that `ssh-keygen` puts next to a receipt. chips does not open it,
  but `<id>.txt` must be there.
- chips does not look at a name in the lock that starts with a dot.
- **When something is wrong, chips ends with 3.** Standard error has a line for each wrong file in
  the lock. It starts with the path, a colon and a space. An example of a path is
  `chips.lock/RQ-one-door.txt`. The same is true for `<receipt>`, with its name as typed. When the
  reader of day 7 gives a line number, the line starts with `<path>:<line>:` and a space. chips
  looks at all of them, so you see each wrong one. The lines for the lock are in the order of the
  bytes of their paths, and the line for `<receipt>` is the last.
- chips does not repair the lock. A damaged file stays, also when the new receipt is for the same
  requirement. A person deletes it.
- **Only a receipt for the words of today.** Its id must be in the list. Its fingerprint must be
  that of the requirement as it is now. When this is not so, chips ends with 1. Then standard error
  has a line with `requirement:`, a space and a reason. Another receipt in the lock can be for old
  words. That is no error for `chips save`.
- A name such as `Chips.lock` in `<folder>` is wrong too, because some computers treat it as
  `chips.lock`. A `chips.lock` that is not a folder is also wrong. chips ends with 3 here too, and
  the line starts with the name, a colon and a space.
- chips refuses a link in the lock, and [The Lock Follows No
  Link](../../docs/epics/lock/requirements/RQ-lock-follows-no-link.md) says how. When somebody stops
  chips in the middle, the file has the old receipt or the new one, and never a half. [Save Never
  Leaves Half a Receipt](../../docs/epics/lock/requirements/RQ-save-never-leaves-half-a-receipt.md)
  says how. No case shows these two.
- With another number of words, chips ends with 2 and standard error shows `chips save <folder>
  <receipt>`. `chips save --help` shows the same on standard output and ends with 0.
- When chips does not end with 0, standard output stays empty.

**What is new in the cases?**

This is the first command that writes a file. From today, each case of each day also looks at the
files after your program ends. [The page about the days](../README.md) says how, below `after/`.

**If you write in Rust**

The lock is a crate of its own, and it can use the crate of day 9. [The
architecture](../../docs/architecture.md#the-crates) says where code goes that two crates need.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash. You need `receipt.txt` of day
6:

```sh
mkdir -p docs/requirements
cp door.md docs/requirements/RQ-one-door.md
chips save . receipt.txt
cmp receipt.txt chips.lock/RQ-one-door.txt && echo same

touch marker
chips save . receipt.txt
find chips.lock -newer marker
```

The last command prints nothing, because the second save wrote nothing.

The cases for links and a full disk run only on Linux. Some things have no case: a program that
somebody stops, and the reason in a message. So check them yourself.

## New today: put the lock in Git

The lock belongs in your repository, next to the documents. Then Git records an author and a date
for each change of a receipt. Your team can also review it as other changes. chips does nothing for
this.

Three things to know:

- **Give each computer the same bytes.** On Windows, Git can change the line ends of a file. Then
  the file has another fingerprint. Write your documents with the line end `\n`, and put these two
  lines in the file `.gitattributes`:

  ```text
  docs/**/*.md text eol=lf
  chips.lock/** -text -merge
  ```

- **A merge stops when two people save different receipts for the same requirement.** With `-merge`,
  Git does not mix the lines of the two. It keeps the file of your branch and tells you that there
  is a conflict. Test again, sign and save the new receipt, and run `git add` for it. Without
  `-merge`, Git can make one receipt from the lines of two, and nobody made that receipt.
- **A receipt in the lock is not yet a proof.** The lock holds what somebody saved. A receipt in it
  can be old, or can have no signature. The question "is all of this still true?" comes on day 13.

**New words:** [lock](../../docs/dictionary/lock.md)

**The idea behind it:** [atomic step](../../docs/concepts/atomic-step.md)

**Requirements of this day**

- [A File in the Lock Needs Its
  Requirement](../../docs/epics/lock/requirements/RQ-file-in-the-lock-needs-its-requirement.md)
- [The Lock Follows No Link](../../docs/epics/lock/requirements/RQ-lock-follows-no-link.md)
- [The Lock Has One Clear Name](../../docs/epics/lock/requirements/RQ-lock-has-one-clear-name.md)
- [The Lock Has One File for Each
  Receipt](../../docs/epics/lock/requirements/RQ-lock-has-one-file-for-each-receipt.md)
- [The Lock Is Read in Full](../../docs/epics/lock/requirements/RQ-lock-is-read-in-full.md)
- [Only Save Writes a File](../../docs/epics/lock/requirements/RQ-only-save-writes-a-file.md)
- [Save Answers With the File](../../docs/epics/lock/requirements/RQ-save-answers-with-the-file.md)
- [Save Names Each Unclear
  File](../../docs/epics/lock/requirements/RQ-save-names-each-unclear-file.md)
- [Save Never Leaves Half a
  Receipt](../../docs/epics/lock/requirements/RQ-save-never-leaves-half-a-receipt.md)
- [Save Takes Only a Receipt of
  Today](../../docs/epics/lock/requirements/RQ-save-takes-only-a-receipt-of-today.md)
- [Save Takes Two Words](../../docs/epics/lock/requirements/RQ-save-takes-two-words.md)
- [A Save With No Change Writes
  Nothing](../../docs/epics/lock/requirements/RQ-save-with-no-change-writes-nothing.md)

**Decisions of this day**

- [Chips Deletes Nothing](../../docs/epics/lock/decisions/DD-chips-deletes-nothing.md)
- [The Lock Is a Folder](../../docs/epics/lock/decisions/DD-lock-is-a-folder.md)
