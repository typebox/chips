# Day 6: the receipt

You have a requirement, a build, and evidence that a tool said `pass`. All three are on your desk.
Are you done?

Look again. The evidence is from Monday. On Tuesday somebody changed one word of the requirement. On
Wednesday you made a new build. Each of the three is good, and together they say nothing. No tool
ever tested **this** build against **this** requirement.

That is how most false reports start. Nobody lies. Somebody puts three good papers into one folder.

Today chips looks at all three at the same time. When they agree, it writes a **receipt**:

```text
receipt: 1
requirement: RQ-one-door
requirement-sha256: 064bc3ebfc25c5ed1a97015a61e28a4922851a8fac2470125c81a037a50921a3
build-sha256: 221dd9a75970db077b86f8a4b7a3ea9645dad8c532e27f8cae0fbd940674fa0f
verdict: pass
tool: door-test
tool-version: 2.1.0
```

It is the evidence of day 5 with one line before it. The `1` is the number of this form. The new
thing is not the text. The new thing is that chips refused to write it until all three agreed.

**Your task**

- `chips receipt <requirement> <build> <evidence>` takes the names of three files. It looks at three
  points, and each point has a word. When all three points agree, it prints the line `receipt: 1`
  and then each byte of the evidence with no change. It ends with 0. Each line ends with `\n`, also
  on Windows.
- `requirement` agrees when the id and the fingerprint in the evidence are those of the requirement.
- `build` agrees when the fingerprint in the evidence is that of the build.
- `verdict` agrees when it is `pass`.
- When one or more do not agree, the answer is no, so chips ends with 1. For each one that does not
  agree, standard error has its word (`requirement`, `build` or `verdict`), a colon, a space and a
  reason. An example is `build: the evidence is for another build`. It does not name one that
  agrees.
- chips accepts only evidence that `chips evidence` can print, byte for byte: six lines, in order,
  with the limits of day 5. A fingerprint has 64 characters from `0` to `9` and `a` to `f`. An id
  has the form of day 4. Nothing comes after the sixth line.
- With other evidence there is no answer, so chips ends with 3. It stops at the first wrong line,
  and standard error has `<file>:<line>:`, a space and a reason. `<file>` is the name as typed. A
  missing line is wrong at the number that it must have, so an empty file is wrong at line 1. Text
  after the sixth line has the number 7.
- The evidence is in UTF-8 and has at most 1 MiB. chips checks that before it reads a line. So a
  message about it has `<file>:`, a space and a reason, and no line number.
- When chips cannot read one of the files, it ends with 3, and the message names the file. When it
  refuses the requirement, it ends with 3 too. This is so also when one of the points is a clear no.
  The message about the requirement is as on day 4. The build can have any size.
- With another number of words, chips ends with 2 and standard error shows `chips receipt
  <requirement> <build> <evidence>`. `chips receipt --help` shows the same on standard output and
  ends with 0.
- When chips does not end with 0, standard output stays empty.
- The receipt depends only on the bytes of the three files. It has no date in it, and no name of a
  file.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash.

Take the first line away, and you must have the evidence again. `sha256sum` gives the two
fingerprints. The receipt is also YAML, so PyYAML can read it as on day 5.

```sh
chips evidence door.md app pass door-test 2.1.0 > evidence.txt
chips receipt door.md app evidence.txt > receipt.txt
tail -n +2 receipt.txt | cmp - evidence.txt && echo same
sha256sum door.md app
```

Then break it. Add one space at the end of `door.md`, and ask for the receipt again. Which word is
on standard error?

Then take the space away and make the receipt one more time. It must work again, because day 7 uses
these files.

Some things have no case: a very large build, the reason in a message, and random files. So check
them yourself.

**The proof**

You can leave the proof out, because no case needs it.

On day 5 chips wrote lines. Today it reads them. If the two do not agree in one small thing, a
person sees `fail` and the program sees `pass`. [PROOF.md](PROOF.md) says which small function the
proof needs.

## "No", or no answer

On day 3, `chips verify` had both. Today you need them again, and it is easier to mix them:

| What happened | What chips says | Exit code |
|---|---|---|
| The evidence says `fail` | No | 1 |
| The evidence is for another build | No | 1 |
| Nobody can read the evidence | No answer | 3 |
| The build is not there | No answer | 3 |

Why does it matter? A person who gets a "no" repairs the program. A person who gets no answer
repairs the pipeline. When a tool mixes the two, people search in the wrong place. After some time
they stop reading its messages.

**New words:** [receipt](../../docs/dictionary/receipt.md)

**The ideas behind it:** [proof and test](../../docs/concepts/proof-and-test.md),
[invariant](../../docs/concepts/invariant.md)

**Requirements of this day**

- [Evidence Reads Back the
  Same](../../docs/epics/receipt/requirements/RQ-evidence-reads-back-the-same.md)
- [A Receipt Has One Form](../../docs/epics/receipt/requirements/RQ-receipt-has-one-form.md)
- [The Same Input Gives the Same
  Receipt](../../docs/epics/receipt/requirements/RQ-receipt-is-the-same-each-time.md)
- [A Receipt for a Build of Any
  Size](../../docs/epics/receipt/requirements/RQ-receipt-memory-stays-small.md)
- [A Receipt Needs All Three to
  Agree](../../docs/epics/receipt/requirements/RQ-receipt-needs-all-to-agree.md)
- [A Receipt Reads Only Exact
  Evidence](../../docs/epics/receipt/requirements/RQ-receipt-reads-only-exact-evidence.md)
- [Receipt Takes Three Words](../../docs/epics/receipt/requirements/RQ-receipt-takes-three-words.md)

**Decisions of this day**

- [A Receipt Holds the Evidence As It
  Is](../../docs/epics/receipt/decisions/DD-receipt-holds-the-evidence.md)
- [A Receipt Is Plain Lines](../../docs/epics/receipt/decisions/DD-receipt-is-plain-lines.md)
