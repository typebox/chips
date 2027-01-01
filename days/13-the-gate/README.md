# Day 13: the gate

It is Friday, and the new door program is ready. "Can we send it?" asks the boss.

Ana looks in the lock. There are 200 receipts, so it looks good. She opens the first ten, and they
are good too. "I think so," she says.

Requirement 143 has a receipt for the build of last week. Requirement 178 has no signature. The fire
exit is new, and it has no receipt at all.

Today chips answers the boss. It looks at all 200, and it does not say "I think so".

**Your task**

- `chips gate <folder> <build> <signers>` is the **gate**. It says yes only when each requirement in
  the list of day 9 has a current receipt in the lock.
- `<folder>` holds the documents and the lock. `<build>` and `<signers>` are names of two files, as
  on day 8. They can be outside `<folder>`.
- For each requirement, there are three files in play. The requirement is where day 9 found it. The
  receipt is `chips.lock/<id>.txt`, and its signature is `chips.lock/<id>.txt.sig`. The rules for
  "current" are those of day 8, so do not write them a second time.
- **Yes:** it prints one line for each requirement, with the id, two spaces and the name of the
  signer as `<signers>` has it. Then it ends with 0:

  ```text
  RQ-back-door  ben@example.com
  RQ-one-door  ana
  ```

- **No:** it ends with 1, and standard output stays empty. Standard error has one line for each
  **finding**. It has the id, a word, and a reason in your own words:

  ```text
  RQ-back-door: build: this is not the build of the receipt
  RQ-fire-exit: receipt: there is no receipt in the lock
  RQ-one-door: requirement: this is not the requirement of the receipt
  RQ-one-door: signature: there is no signature next to the receipt
  ```

- The word is `receipt` when the lock has no receipt for the requirement. That is then its only
  finding. When there is a receipt, the words are the points of day 8: `requirement`, `build` and
  `signature`. Name each one that does not agree, and no other one. A signature that is not there
  does not agree.
- The gate does not stop at the first finding, and it writes no other line, such as a summary. The
  lines are in the order of the bytes of the ids. For one id, `requirement` comes first, then
  `build`, and then `signature`.
- With no lock, each requirement has the finding `receipt`. That is a "no", and not an error.

**When there is no answer**

- **First the documents.** When `chips find` has no list, `chips gate` gives the same messages, says
  nothing more, and ends with 3. So a repository with no requirement never gets a yes.
- **Then all the other files, before the first finding.** When chips refuses one or more of them, it
  ends with 3.

chips refuses these files:

- Each file that `chips save` refuses in the lock. A signature with no receipt is one, and so is a
  receipt of a requirement that is gone.
- A signature that does not have the form of day 3. chips reads each signature that has its receipt
  next to it, also when it refuses that receipt.
- A `<signers>` that does not have the form of day 3.
- A `<build>` that is not a regular file.
- Each file that chips cannot read.

**The lines for these files**

- Standard error has one line for each file that chips refuses. It has no line for a finding, and no
  other line. The line starts with the path, a colon and a space. It starts with `<path>:<line>:`
  and a space when the reader of day 7 gives a line number. The lines for the lock come first, in
  the order of the bytes of their paths, such as `chips.lock/RQ-one-door.txt.sig`. Then comes the
  line for `<build>`, and then the line for `<signers>`, each with its name as typed.

**The command line**

- With another number of words, chips ends with 2 and standard error shows `chips gate <folder>
  <build> <signers>`. `chips gate --help` shows the same on standard output and ends with 0. In
  `chips gate . --help signers`, `--help` is the name of the build.

**What the gate must not do**

- It opens each file one time and reads it one time. This is true for each requirement too: the
  fingerprint comes from the bytes that day 9 read.
- It runs no test, reads no report, starts no other program, and uses no network and no AI. The same
  files give the same answer on each day.
- For a build of 1 GiB, it uses less than 64 MiB of memory.

**Is there an easy way to be wrong?**

Look at each receipt in the lock. When all of them are current, say yes. Or not?

Which requirement does this program never look at?

**If you write in Rust**

The gate is a crate of its own, and it uses the crates of day 9 and day 10. Give the crate of day 10
a public function that reads the lock, and let `chips save` use it too. That function does not open
a signature. The gate does, and the line for a wrong signature has its place between the other lines
of the lock. The list of day 9 can have the fingerprint of each requirement next to its path. The
code that opens a signature is in the crate `chips`, and so is the purpose `chips-receipt`. A plugin
cannot use that. [The architecture](../../docs/architecture.md#the-crates) says where it goes.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash. You need the files of days 7
and 10:

```sh
chips gate . app signers
cp receipt.txt.sig chips.lock/RQ-one-door.txt.sig
chips gate . app signers
```

The first answer is a no, because the lock has no signature yet. The second one is a yes. These
commands ask the same questions with no chips, and their last line is `current`:

```sh
id=RQ-one-door
receipt=chips.lock/$id.txt
grep "$(sha256sum < docs/requirements/$id.md | cut -c 1-64)" $receipt &&
  grep "$(sha256sum < app | cut -c 1-64)" $receipt &&
  ssh-keygen -Y verify -f signers -I ana -n chips-receipt -s $receipt.sig < $receipt &&
  echo current
```

The cases for links, pipes and a full disk run only on Linux. Some things have no case:

- A very large build. Try two of 1 GiB that differ only in the last byte.
- How often chips opens a file, and the dates of files.
- A file that chips has no permission to read.
- The network and other programs, and the reason in a message.

So check them yourself.

## New today: where the gate belongs

**Run the gate for a release.** A receipt is for one exact build, so each new build needs new
receipts and new signatures. When you run the gate for each commit, it says no all day, and people
stop looking. Run it at the moment when you want to send something to a user.

**Keep the list of signers away from the change.** The gate believes the list. When the person who
changes the code can also change the list, they can add their own key. So take the list from a place
that this person cannot change alone.

**Look at the exit code.** A script must stop at each code that is not 0. A "no" is 1, and "no
answer" is 3. Both of them mean that you do not send.

**Know what a yes does not say.** The gate knows only the requirements that somebody wrote. It
cannot say that one is missing. All that day 8 said about a yes is also still true: a person can
sign and not read.

Try the gate on chips itself. It says no, and it is right: many requirements of the first days have
no receipt, and nobody signed the others. When will it say yes? The plan has that for day 26.

**New words:** [finding](../../docs/dictionary/finding.md), [gate](../../docs/dictionary/gate.md)

**The idea behind it:** [pure function](../../docs/concepts/pure-function.md)

**Requirements of this day**

- [Common Tools Agree With the
  Gate](../../docs/epics/gate/requirements/RQ-gate-agrees-with-common-tools.md)
- [The Answer of the Gate Comes Only From the
  Files](../../docs/epics/gate/requirements/RQ-gate-answer-comes-from-the-files.md)
- [The Gate Has No Answer for Unclear
  Files](../../docs/epics/gate/requirements/RQ-gate-has-no-answer-for-unclear-files.md)
- [The Gate Takes a Build of Any
  Size](../../docs/epics/gate/requirements/RQ-gate-memory-stays-small.md)
- [The Gate Names Each Finding](../../docs/epics/gate/requirements/RQ-gate-names-each-finding.md)
- [The Gate Needs Each Current
  Receipt](../../docs/epics/gate/requirements/RQ-gate-needs-each-current-receipt.md)
- [The Gate Opens Each File One
  Time](../../docs/epics/gate/requirements/RQ-gate-opens-each-file-one-time.md)
- [A Yes From the Gate Shows Who
  Signed](../../docs/epics/gate/requirements/RQ-gate-shows-who-signed.md)
- [The Gate Takes Three Words](../../docs/epics/gate/requirements/RQ-gate-takes-three-words.md)

**Decisions of this day**

- [The Gate Has Its Own Rule](../../docs/epics/gate/decisions/DD-gate-has-its-own-rule.md)
- [The Gate Reads Receipts Only](../../docs/epics/gate/decisions/DD-gate-reads-receipts-only.md)
- [The Gate Takes One Build](../../docs/epics/gate/decisions/DD-gate-takes-one-build.md)
