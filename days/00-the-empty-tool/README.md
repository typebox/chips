# Day 0: the empty tool

New here? [The introduction](../../docs/introduction.md) says what chips is for, on one page.

**The repository chips-play has the code of this day already.** So day 0 shows you how a day works.
Do you use another language? Then write this program yourself.

Before chips can say anything that you trust, it must be honest about what it cannot do.

Make a program with the name `chips` that has no commands. When you give it a word that it does not
know, it must say so, and it must not end as if all is well. A script reads only the exit code, so
the exit code carries the answer:

| Exit code | Meaning |
|---|---|
| 0 | The work is done, and the answer is yes. |
| 1 | The work is done, and the answer is no. |
| 2 | The command line is wrong. Nothing was done. |
| 3 | The work could not be done, so there is no answer. |

The difference between 1 and 3 matters on each later day. "The signature is bad" and "I could not
read the signature" are not the same statement.

**Your task**

- `chips` with no command ends with 2 and says that there is no command.
- `chips nonsense` ends with 2, and the message names the word.
- `chips --help` ends with 0 and shows how to use it.
- The messages about a wrong command line go to standard error. Standard output stays empty.

## New today: say what must be true

The puzzle teaches you. It is not exact enough to be the last word, so the last word is in small
documents.

- A **requirement** says one thing about chips that is true or false.
- A **decision** says what we chose, and the reason.

Each document has an id, such as `RQ-exit-code-is-the-answer`. Open the folder of a case and read
its file `proves`: it names the requirements that the case shows. So you can go from a statement to
the test of it, and back. On day 4 chips learns to read these documents, and at the end it checks
itself with them.

The documents of one subject are together in a folder, an **epic**. [The list of
epics](../../docs/epics/README.md) is short today and grows with the days.

**The idea behind it:** [yes, no and unknown](../../docs/concepts/yes-no-unknown.md)

**Requirements of this day**

- [An Error Keeps Standard Output
  Empty](../../docs/epics/command-line/requirements/RQ-errors-keep-stdout-empty.md)
- [The Exit Code Is the
  Answer](../../docs/epics/command-line/requirements/RQ-exit-code-is-the-answer.md)
- [Help Shows the Usage](../../docs/epics/command-line/requirements/RQ-help-shows-the-usage.md)
- [An Unknown Command Is
  Refused](../../docs/epics/command-line/requirements/RQ-unknown-command-is-refused.md)

**Decisions of this day**

- [The Cases Are the Contract](../../docs/epics/foundations/decisions/DD-cases-are-the-contract.md)
- [chips Is Never the Judge](../../docs/epics/foundations/decisions/DD-chips-is-never-the-judge.md)
- [Plugins Are Compiled In](../../docs/epics/foundations/decisions/DD-plugins-are-compiled-in.md)
- [An Id Is a Short Name](../../docs/epics/foundations/decisions/DD-ids-are-short-names.md)
