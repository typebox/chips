# Day 0: the empty tool

Before chips can say anything that you trust, it must be honest about what it cannot do.

Build a program with the name `chips` that has no commands. When you give it a word that it does
not know, it must say so, and it must not end as if all is well. A script reads only the exit
code, so the exit code carries the answer:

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
