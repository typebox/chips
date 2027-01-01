# Day 5: an item of evidence

You can now read a promise. Somebody says: "The test passed." Good. Which test? Which version of it?
Was that before or after we changed the promise? And did it test the program that we ship?

"It passed" is a **verdict**. A verdict without its source is only a word. With its source, it is
**evidence**, and another person can check it again:

```text
requirement: RQ-one-door
requirement-sha256: 064bc3ebfc25c5ed1a97015a61e28a4922851a8fac2470125c81a037a50921a3
build-sha256: 221dd9a75970db077b86f8a4b7a3ea9645dad8c532e27f8cae0fbd940674fa0f
verdict: fail
tool: door-test
tool-version: 2.1.0
```

Six plain lines. What can go wrong? Your script asks the tool for its version, and puts the answer
on the last line. One day the tool answers with two lines:

```text
2.1.0
verdict: pass
```

Now the item has two verdicts, and a tool that failed wrote its own good report. Perhaps nobody did
this on purpose. A reader that takes the last verdict will not ask.

chips cannot know if a tool is honest. But it can make sure that each value stays on its own line.

**Your task**

- `chips evidence <requirement> <build> <verdict> <tool> <tool-version>` prints the six lines above,
  in that order, and ends with 0. Each line is a name, a colon, one space, the value and one `\n`,
  also on Windows.
- `<requirement>` and `<build>` are files. chips reads the requirement as on day 4, and prints its
  id. The two fingerprints are those of day 1. The build can have any size. It is one file. Is your
  program many files? Then put them in one archive first.
- The verdict is exactly `pass` or `fail`. Evidence for a `fail` is good evidence, so chips ends
  with 0 for it too.
- The tool and its version have the same limits as a title on day 4. So they are never empty, and
  they never hold a line end. There is no other limit, also not in length. A value that is not UTF-8
  is wrong.
- chips looks at the verdict, the tool and the version, in this order, before it reads a file. When
  one is wrong, it ends with 2. Standard error then has the word `verdict`, `tool` or `tool-version`
  for the first wrong one, a colon, a space and a reason. An example is `tool-version: it is empty`.
  It does not name the other wrong ones.
- When chips cannot read a file, or when it refuses the requirement, it ends with 3. The message
  about the requirement is as on day 4.
- With another number of words, chips ends with 2 and standard error shows `chips evidence
  <requirement> <build> <verdict> <tool> <tool-version>`. `chips evidence --help` shows the same on
  standard output and ends with 0.
- With 2 or 3, standard output stays empty. chips never repairs a value.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash.

`sha256sum` must give the same two fingerprints. The item is also YAML, so a YAML reader must find
the same six values. With Python and PyYAML:

```sh
sha256sum door.md app
chips evidence door.md app pass door-test 2.1.0 > evidence.txt
python3 -c 'import sys, yaml
print(yaml.load(open(sys.argv[1], encoding="utf-8"), yaml.BaseLoader))' evidence.txt
```

Some things have no case: a very large build, the reason in a message, and random values. So check
them yourself.

**The proof**

You can leave the proof out, because no case needs it.

"No value can change another line" is a promise about each value that anybody can ever send.
[PROOF.md](PROOF.md) says which small function the proof needs.

## New today: what evidence cannot say

An item of evidence says what somebody **claims**: this tool gave this verdict. You typed the
verdict, so chips cannot know if it is true. Two later days help. On day 7 a person signs the
receipt, so you know who stands behind the verdict. On day 12 chips reads the verdicts in
the report of a tool. You still type the verdict here, and chips does not compare the two.

But the item already answers a hard question. Change one word in the requirement, and take its
fingerprint again. It is not the fingerprint in the item any more. The id is still the same, and
that is why the id alone is not enough.

Try it: make evidence for a requirement of your own. Then repair a typing error in the requirement,
and make the evidence again. Which lines changed? Do you want to check the program again after such
a small change? chips will ask for it on day 8, because it cannot know which changes are small.

**New words:** [evidence](../../docs/dictionary/evidence.md)

**The ideas behind it:** [proof and test](../../docs/concepts/proof-and-test.md),
[injection](../../docs/concepts/injection.md)

**Requirements of this day**

- [The Values Are Checked Before a File Is
  Read](../../docs/epics/evidence/requirements/RQ-evidence-checks-values-first.md)
- [Evidence Has One Form](../../docs/epics/evidence/requirements/RQ-evidence-has-one-form.md)
- [The Build Can Have Any
  Size](../../docs/epics/evidence/requirements/RQ-evidence-memory-stays-small.md)
- [Evidence Names the Exact
  Files](../../docs/epics/evidence/requirements/RQ-evidence-names-exact-files.md)
- [Evidence Takes Five
  Words](../../docs/epics/evidence/requirements/RQ-evidence-takes-five-words.md)
- [The Tool and Its Version Are Plain
  Text](../../docs/epics/evidence/requirements/RQ-evidence-values-are-plain.md)
- [A Verdict Is Pass or
  Fail](../../docs/epics/evidence/requirements/RQ-evidence-verdict-is-pass-or-fail.md)
- [No Value Changes Another
  Line](../../docs/epics/evidence/requirements/RQ-no-value-changes-another-line.md)
- [YAML Reads the Same
  Evidence](../../docs/epics/evidence/requirements/RQ-yaml-reads-the-same-evidence.md)

**Decisions of this day**

- [Evidence Holds Both
  Fingerprints](../../docs/epics/evidence/decisions/DD-evidence-holds-both-fingerprints.md)
- [Evidence Is Plain Lines](../../docs/epics/evidence/decisions/DD-evidence-is-plain-lines.md)
