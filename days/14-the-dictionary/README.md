# Day 14: the dictionary

Ben writes a requirement: "The door has a sensor." Eve writes the next one: "The detector sends a
signal."

The builder orders two parts. The bill comes on Tuesday.

Ana wrote a dictionary long ago. It says "sensor", and under it: "Do not use: detector". But nobody
reads a dictionary before they write. So today chips reads it for them.

**Your task**

- `chips words <folder>` looks for the words that the dictionary in `docs/dictionary` does not want.
  It looks in each requirement, each decision and each lens below `docs`. The rules of day 9 say
  which files these are.
- **Yes, the words are right:** it ends with 0 and says how much it read:

  ```text
  documents: 5
  terms: 2
  ```

- **No:** it ends with 1, and standard output stays empty. Standard error has one line for each
  place:

  ```text
  docs/epics/house/requirements/RQ-door-opens.md:5: detector: write sensor
  ```

- The line has the path, the number of the line where the wrong word starts, the wrong word, and the
  term. Both words have the letters of the dictionary, also when the text has a capital.
- The lines are in the order of the bytes of the paths, and then in the order of the text. There is
  no other line.

**What is a term?**

[This is one of our own terms](../../docs/dictionary/fingerprint.md). It has a header, a meaning,
and a line with the wrong words.

<!-- show ../../docs/dictionary/fingerprint.md -->

- Each file `docs/dictionary/*.md` is a term, but `README.md` is not. chips refuses each other file
  there.
- [A Term Has One Form](../../docs/epics/words/requirements/RQ-term-has-one-form.md) has the exact
  rule. These are its most important parts.
- The header has one line `term:`. chips does not look at the other lines of the header, such as
  `day:`.
- The wrong words are in the paragraph that starts with `**Do not use:**`, with a comma between
  them. It can go on in the next line, and it ends at an empty line. A term with no such paragraph
  is fine.
- **One word has one meaning.** A word is in the dictionary one time, as a term or as a wrong word.
  When it is there two times, chips refuses each file that has it.

**What is a word?**

- The characters of a word are `A` to `Z`, `a` to `z`, `0` to `9`, and each character from U+00C0
  on. Those from U+2000 to U+206F are not. A `-` between two characters of a word is a part of the
  word too. So `detector` is not in `detectors`, and not in `smoke-detector`.
- `A` to `Z` are the same as `a` to `z`. No other two characters are the same.
- A term or a wrong word can have more than one word, such as `test case`. Spaces, tabs and line
  ends can be between the words, but no empty line.
- At each word of the text, **the longest term or wrong word that starts there wins**. After it,
  chips goes on. When `alarm bell` is a term and `bell` is a wrong word, "alarm bell" is right.

**What is text?**

- In the header, only the value of `title` is text.
- Code is not text, in a block or between backticks. The target of a link and an address with
  `http://` or `https://` are not text either.
- [Words Looks Only at Text](../../docs/epics/words/requirements/RQ-words-looks-only-at-text.md) has
  the exact rule for each part. It is short, and the cases follow it.

**When there is no answer**

- First the documents. When `chips find` has no list, `chips words` gives the same messages, says
  nothing more, and ends with 3.
- Then all terms and documents, before the first wrong word. chips refuses a term that does not have
  the form above, and a document that is not in UTF-8 or has more than 1 MiB. It also refuses
  `docs/dictionary` when no file there has the name of a term.
- When it refuses one or more, it ends with 3. Standard error has one line for each, in the order of
  the bytes of the paths. The line starts with the path, or with `<path>:<line>` when one line is
  wrong. Then come a colon, a space and a reason in your own words.
- With no folder, or with more than one, chips ends with 2 and standard error shows
  `chips words <folder>`. `chips words --help` shows the same on standard output and ends with 0.

**Is there an easy way to be wrong?**

Take each line of a document, and look in it for each wrong word. Two lines of code can do that.

This program finds `rat` in "separate". And what does it find when "test" ends one line, and "case"
starts the next one?

**If you write in Rust**

This is a plugin in a crate of its own, `chips-words`. The crate of day 9 knows the kind of each
document. Give it a public function that returns all documents, and not only the requirements. The
walk of day 9 also gives you the files of the dictionary.

**Check it with a tool that knows nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash:

```sh
mkdir -p docs/requirements docs/dictionary
printf -- '---\nid: RQ-one-door\ntitle: One Door\n---\nThe door has a detector.\n' > docs/requirements/RQ-one-door.md
printf -- '---\nterm: sensor\n---\nA part that sees.\n\n**Do not use:** detector\n' > docs/dictionary/sensor.md
chips words .
grep -rniw detector docs/requirements
```

`chips` and `grep` name the same line. `grep` knows no terms and no code, so it often finds more.

Some things have no case, so check them yourself: a file that chips cannot read, very large
documents, and the reason in a message.

## New today: a small "no"

This "no" is not like the "no" of the gate. A wrong word does not make a build wrong, and you can
send the build today.

So `chips gate` never asks `chips words`. When one tool shouts for each small thing, people stop
listening to it. Then they also miss the day when it is serious.

You can still run `chips words` for each change, because it is quick and needs no build. The best
time to change a word is the day when somebody writes it.

Look at what the tool does not do. It cannot see that a sentence is wrong, or that two people mean
two things with one right word. It knows only the words that a person wrote in the dictionary.

**New words:** [term](../../docs/dictionary/term.md)

**The idea behind it:** [growth of time](../../docs/concepts/growth-of-time.md)

**Requirements of this day**

- [A Term Has One Form](../../docs/epics/words/requirements/RQ-term-has-one-form.md)
- [A Wrong Word Is a Whole
  Word](../../docs/epics/words/requirements/RQ-wrong-word-is-a-whole-word.md)
- [Common Tools Find the Same
  Words](../../docs/epics/words/requirements/RQ-words-agrees-with-common-tools.md)
- [One Word Has One Meaning](../../docs/epics/words/requirements/RQ-one-word-has-one-meaning.md)
- [The Longest Word Wins](../../docs/epics/words/requirements/RQ-longest-word-wins.md)
- [Words Has No Answer for Unclear
  Files](../../docs/epics/words/requirements/RQ-words-has-no-answer-for-unclear-files.md)
- [Words Looks Only at Text](../../docs/epics/words/requirements/RQ-words-looks-only-at-text.md)
- [Words Names Each Wrong
  Word](../../docs/epics/words/requirements/RQ-words-names-each-wrong-word.md)
- [Words Reads Each Text One
  Time](../../docs/epics/words/requirements/RQ-words-reads-each-text-one-time.md)
- [Words Takes One Folder](../../docs/epics/words/requirements/RQ-words-takes-one-folder.md)

**Decisions of this day**

- [chips Knows No Grammar](../../docs/epics/words/decisions/DD-chips-knows-no-grammar.md)
- [Words Never Stop the Gate](../../docs/epics/words/decisions/DD-words-never-stop-the-gate.md)
