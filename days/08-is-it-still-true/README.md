# Day 8: is it still true?

In spring, Ana tested the door, read the receipt and signed it. All was good. Now it is autumn, and
you have five files on your desk. They are the requirement, the program, the receipt, the signature,
and a list of the people that you trust.

Is the promise still true?

You cannot see it. The receipt looks the same as in spring, and it always will. It is a photo. But
the world went on:

- Somebody made the requirement more strict. The test of spring never looked at the new words.
- Somebody made a new build. Nobody tested that one.
- Ana left, and her key is not in your list any more.

This is the question that chips exists for. All the days before were tools to answer it.

**Your task**

- `chips check <requirement> <build> <receipt> <signature> <signers>` takes the names of five files.
  It says if the receipt is **current**. That is so when three points still agree with it:
  `requirement`, `build` and `signature`.
- The point `requirement` agrees when the id and the fingerprint in the receipt are those of the
  requirement.
- The point `build` agrees when the fingerprint in the receipt is that of the build.
- The point `signature` agrees when a person in the list signed exactly this receipt, for the
  purpose `chips-receipt`.
- Yes: it prints what `chips verify-receipt` prints, the line `signer: <name>` and then each byte of
  the receipt. It ends with 0.
- No: it ends with 1. For each point that does not agree, standard error has its word, a colon, a
  space and a reason. An example is `build: this is not the build of the receipt`. It does not name
  a point that agrees. So when two points do not agree, you see both.
- When chips cannot read one of the five files, or when one has a wrong form, there is no answer. It
  ends with 3, and the message names at least one such file. This comes before a "no".
- The forms are those of the days before. The requirement is as on day 4, and the receipt as on day
  7. The signature and the list are as on day 3. A wrong line in the requirement or in the receipt
  has the message `<file>:<line>:`, a space and a reason. The file has its name as typed. You have a
  reader for each of them, so do not write a second one.
- The build is a regular file of any size. For a build of 1 GiB, chips uses less than 64 MiB of
  memory.
- chips opens the file of each of the five names one time and reads it one time, as the receipt on
  day 7.
- The answer depends only on the bytes of the files. Their names, their dates and the time of today
  change nothing.
- With another number of words, chips ends with 2. Standard error then shows `chips check
  <requirement> <build> <receipt> <signature> <signers>`. `chips check --help` shows the same on
  standard output and ends with 0.
- When chips does not end with 0, standard output stays empty.

**An easy way to cheat?**

The build is new, and `chips check` says `build`. Somebody opens the receipt and puts the new
fingerprint in it. Now the build agrees. Run the check in your head: what does it say now?

**The proof**

You can leave the proof out, because no case needs it.

Everything of the last days comes together in one "yes". So one small function gives it, and a proof
tool tries to make it wrong. [PROOF.md](PROOF.md) says what the function must look like.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash.

Use the files of day 7. You can repeat each yes by hand. Compare the id and the two fingerprints
with those in the receipt:

```sh
chips check door.md app receipt.txt receipt.txt.sig signers

head -3 door.md
sha256sum door.md app

cat receipt.txt
ssh-keygen -Y verify -f signers -I ana -n chips-receipt -s receipt.txt.sig < receipt.txt
```

Some things have no case: a very large build, how often chips opens a file, and the dates of files.
Random files have no case either. So check them yourself.

## New today: what a yes does not say

A yes from chips says a lot: these words, this program, this person, and nothing changed since. It
is as important to know what it does not say.

- **It does not say that a test ran, or that it was good.** A person types `pass`, and chips cannot
  know if it is true. The receipt names the tool, so a person can ask.
- **It does not say that the person was careful.** Ana can sign and not read.
- **It does not say that your list is right.** Whoever writes the list decides who counts. Keep it
  where not everyone can change it.
- **It does not say that the requirement is wise.** chips shows that the signed receipt still fits
  these files. It cannot show that it was the right promise.

chips does not take trust away. It shows you where the trust is: in a tool, a person and a list,
each with a name. Before, nobody could say where it was.

**The core is complete.** With days 0 to 8 you can make a promise, show it, sign it and check it
again years later. Now stop and read the core from the first line to the last. It is small on
purpose, because each later day stands on it.

**New words:** [current](../../docs/dictionary/current.md)

**The ideas behind it:** [proof and test](../../docs/concepts/proof-and-test.md), [check and
use](../../docs/concepts/check-and-use.md), [old copy](../../docs/concepts/old-copy.md)

**Requirements of this day**

- [Common Tools Agree With Each
  Yes](../../docs/epics/current-receipt/requirements/RQ-check-agrees-with-common-tools.md)
- [The Same Files Give the Same
  Answer](../../docs/epics/current-receipt/requirements/RQ-check-gives-the-same-answer-each-day.md)
- [Check Has No Answer for Unclear
  Files](../../docs/epics/current-receipt/requirements/RQ-check-has-no-answer-for-unclear-files.md)
- [Check Takes a Build of Any
  Size](../../docs/epics/current-receipt/requirements/RQ-check-memory-stays-small.md)
- [A Current Receipt Needs All Three to
  Agree](../../docs/epics/current-receipt/requirements/RQ-check-needs-all-three-to-agree.md)
- [Check Opens Each File One
  Time](../../docs/epics/current-receipt/requirements/RQ-check-opens-each-file-one-time.md)
- [A Yes From Check Shows the
  Receipt](../../docs/epics/current-receipt/requirements/RQ-check-shows-who-signed-what.md)
- [Check Takes Five
  Words](../../docs/epics/current-receipt/requirements/RQ-check-takes-five-words.md)

**Decisions of this day**

- [One Small Function Says
  Yes](../../docs/epics/current-receipt/decisions/DD-one-small-function-says-yes.md)
- [Only a Change Makes a Receipt
  Old](../../docs/epics/current-receipt/decisions/DD-only-a-change-ends-a-current-receipt.md)
