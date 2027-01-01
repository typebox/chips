# Day 12: take the verdicts of a run

"The fire exit has a test," says Ben to the inspector, and shows line 9 of the list from day 11.
"Good," they say. "And did it pass?"

Ben opens the page of the last test run. All is green: 212 passed, 1 skipped. Which one was skipped?
It takes ten minutes to find it. It is the fire exit.

Today chips finds that line in a second.

**Your task**

chips does not run the tests. A test tool does that, and it writes a **report**: a file that says
what happened to each test. chips reads the report, and gives each requirement a **verdict**. It is
`pass` only when each test of the requirement ran and passed.

- `chips verdicts <folder> <report>` makes the list of day 11 for `<folder>`. Then it reads the
  report, prints the verdicts and ends with 0:

  ```text
  RQ-back-door
  RQ-fire-exit  fail  features/house.feature:9  skipped
  RQ-one-door  pass
  ```

- **No test, no verdict.** No scenario has the tag of the back door, so its line
  has only the id.
- **For `fail`**, there is one line for each test that did not pass. It has the id, `fail`, the
  place of the test and one word that says what happened. Two spaces are between the parts. The
  order is that of day 11.
- When `chips tests` has no list, `chips verdicts` gives the same messages, and says nothing about
  the report. It ends with 3.
- When something is wrong with the report, there is no list. chips ends with 3, and standard error
  has one line. It starts with `<report>:<number>:` and a space, with the number of the first wrong
  line. When there is no line to name, it starts with `<report>:` and a space. `<report>` is the
  word from the command line.
- With another number of words, chips ends with 2 and standard error shows `chips verdicts <folder>
  <report>`. `chips verdicts --help` shows the same on standard output and ends with 0.

**What is in a report**

The report has the form **Cucumber Messages**. Cucumber can write it, and so can Reqnroll, a test
tool for .NET. The form uses **JSON**, a common way to write data as text. In JSON, an **object** is
between `{` and `}`. It has fields, and each field has a name and a value.

Each line of the report is one message: an object with one field. The name of the field is the kind
of the message, and its value is an object too. This message says that a step passed:

```json
{"testStepFinished":{"testCaseStartedId":"s1","testStepId":"t1","testStepResult":{"status":"PASSED"}}}
```

A test is one scenario with the tag of a requirement. It has one part, or one part for each row of
its examples. The tool makes a plan for each part. Each start of that plan is an **attempt**,
because some tools try again when a test fails.

The messages point to each other with ids. Follow them from the scenario to the result:

| Message | What it is | What chips reads in it |
|---|---|---|
| `source` | The text of a file of Gherkin | `uri`, `data` |
| `gherkinDocument` | The scenarios in that file | `uri`, `feature.children`. Each child can have a `scenario`, or a `rule` with `children` of its own. |
| `pickle` | One part of a test: a scenario, or one row of its examples | `id`, `astNodeIds`: the id of the scenario, and then that of the row when there is one |
| `testCase` | The plan for one pickle | `id`, `pickleId`, `testSteps`: each has an `id`, and `pickleStepId` when it is a step of the scenario |
| `testCaseStarted` | The start of one attempt | `id`, `testCaseId` |
| `testStepFinished` | The result of one step in an attempt | `testCaseStartedId`, `testStepId`, `testStepResult.status` |
| `testCaseFinished` | The end of one attempt | `testCaseStartedId`, `willBeRetried` |
| `testRunStarted`, `testRunFinished` | The start and the end of the run | Only that they are there |

- **In a `scenario`**, chips reads `id`, `location.line` and `examples`. Each of the examples has a
  `tableBody`, which is a list of rows, and each row has an `id`.
- **The `uri`** is the path from day 11, such as `features/house.feature`. On Windows, some tools
  write `\` in it. Read it as `/`. Start the test tool in `<folder>`. When the `uri` is another
  path, or an address such as `file:features/house.feature`, each test in that file is `missing`.
- **A hook** is code that the tool runs before or after a scenario, for example to turn on the
  light. It is in `testSteps` too, but it has no `pickleStepId`.
- **These can be left out:** `feature`, `children`, `scenario`, `rule`, `examples`, `tableBody`,
  `testSteps` and `pickleStepId`. A list that is left out means the same as an empty list.
- **Each other field** in the table must be there. `line` is a whole number from 1, with only
  digits: `9` is good, and `9.0` is not. `willBeRetried` is `true` or `false`. The ids, `uri`,
  `data` and `status` are text. A field that can be left out must have the right type when it is
  there, and `null` is never the right type.
- **Each other message** and each other field means nothing to chips. So a hook for the whole run
  does not count: it is not a part of a test.
- The messages can be in any order. When an id points to no message, that is not an error.
- chips does not count the fields of a line. It reads each kind of message in the table that it
  finds there, so `{}` means nothing.

**When did a test pass?**

1. The text of its file in the report is the text of the file today, byte for byte. Else its word is
   `changed`. One U+FEFF at the start of a text does not count. With no text in the report, the word
   is `missing`. In these two cases, chips does not look at the results.
2. The scenario is in the report with the same `uri` and the same line. It has one or more pickles.
   When it has `examples`, all the tables together have one row or more, and each row has a pickle.
3. Each of these pickles has one `testCase` or more, and each `testCase` has one attempt or more.
   When something in point 2 or 3 is not there, the word is `missing`.
4. Attempts with `willBeRetried: true` do not count. For each `testCase`, there is one other attempt
   or more, and points 5 and 6 are true for each of these.
5. The attempt has its end. Each of the `testSteps` of its `testCase` has a result, and one or more
   of them has a `pickleStepId`.
6. Each result in the attempt is `PASSED`: also a second result of one step, and the result of a
   step that is not in `testSteps`.

The results `FAILED`, `AMBIGUOUS`, `UNDEFINED`, `PENDING` and `SKIPPED` give the same word in small
letters. When points 2 to 6 give more than one word, take the first of these:

```text
failed ambiguous undefined pending skipped unknown missing
```

`unknown` is the word for each of these:

- an attempt with no end, or only attempts that will be retried;
- a step with no result, or with a result that has no word here;
- an attempt of a scenario with no step, also when a hook ran for it.

**What chips refuses in a report**

- A line that is not an object of JSON. A line with only spaces, tabs or a `\r` is fine, and so is
  one U+FEFF at the start of the report.
- A message from the table with a value that is not an object, such as `{"testRunStarted":1}`.
- A field from the table that is not there or has the wrong type.
- The same `id` for two scenarios, two rows, two `pickle` messages, two `testCase` messages or two
  attempts. Two ends of one attempt. The same `uri` in two `source` messages or in two
  `gherkinDocument` messages. The wrong line is that of the second one.
- A second `testRunStarted` or a second `testRunFinished`. When one of the two is not there at all,
  there is no line to name.
- A report that chips cannot read, that is not UTF-8, or that is larger than 64 MiB. There is no
  line to name.

**Is there an easy way to be wrong?**

Look for `FAILED` in the report. When it is not there, all is good. Or not?

A tool that runs only one test also writes a report with no `FAILED` in it. What does your program
say about the tests that did not run?

And a scenario with no step? Some tools call it a pass, because nothing went wrong.

**If you write in Rust**

This day is a crate of its own, and it uses the crate of day 11. Give that crate a public function
for the list, which also gives the bytes of each file with a test. Then both commands use the same
code, and chips reads each file only one time. Read the JSON with `serde_json`, without its default
features and with `std`. [The
decision](../../docs/epics/take-verdicts/decisions/DD-serde-json-reads-the-report.md) says why.

**Check it with tools that know nothing about chips**

One case has a report that Reqnroll wrote. [Check your program by
hand](../README.md#check-your-program-by-hand) says how to start `chips`. Start these commands in
the folder of the repository. On Windows, use Git Bash:

```sh
cd days/12-take-the-verdicts-of-a-run/cases/report-of-reqnroll/files
chips verdicts . report.ndjson
grep -c '"status":"FAILED"' report.ndjson
cd -
```

`grep` prints 1, because only one step failed. chips prints five lines with `fail`, and only one of
them has the word `failed`. A person who looks only for `FAILED` does not see the other four.

Do you have a project with Cucumber or Reqnroll? Let it write a report of this form, and compare the
list of chips with what the tool shows.

Some things have no case, so check them yourself: a report larger than 64 MiB, one that chips cannot
read, and the reason in a message. `serde_json` also refuses some lines that are JSON, for example a
list in a list in a list, 200 deep. Then chips refuses the line too.

## New today: the tool gives the verdict

From day 5, evidence has the verdict that you typed. Now it can be the verdict that the tool gave.
For a requirement with `pass`, use `chips evidence <requirement> <build> pass <tool>
<tool-version>`. The tool is the one that wrote the report, such as Reqnroll, and not chips.

Talk with your team about the word `skipped`. Who can skip a test, and who hears about it?

**New words:** [attempt](../../docs/dictionary/attempt.md),
[report](../../docs/dictionary/report.md)

**The idea behind it:** [log of events](../../docs/concepts/log-of-events.md)

**Requirements of this day**

- [The Last Attempt Decides](../../docs/epics/take-verdicts/requirements/RQ-last-attempt-decides.md)
- [Pass Needs Each Test](../../docs/epics/take-verdicts/requirements/RQ-pass-needs-each-test.md)
- [A Verdict Has the Word of the
  Tool](../../docs/epics/take-verdicts/requirements/RQ-verdict-has-the-word-of-the-tool.md)
- [A Verdict Is for the Tests of
  Today](../../docs/epics/take-verdicts/requirements/RQ-verdict-is-for-the-tests-of-today.md)
- [Verdicts Agrees with the
  Tool](../../docs/epics/take-verdicts/requirements/RQ-verdicts-agrees-with-the-tool.md)
- [Verdicts Lists Each
  Requirement](../../docs/epics/take-verdicts/requirements/RQ-verdicts-lists-each-requirement.md)
- [Verdicts Needs One Full
  Run](../../docs/epics/take-verdicts/requirements/RQ-verdicts-needs-a-full-run.md)
- [Verdicts Needs the List of
  Tests](../../docs/epics/take-verdicts/requirements/RQ-verdicts-needs-the-list-of-tests.md)
- [Verdicts Refuses an Unclear
  Report](../../docs/epics/take-verdicts/requirements/RQ-verdicts-refuses-an-unclear-report.md)
- [Verdicts Takes Two
  Words](../../docs/epics/take-verdicts/requirements/RQ-verdicts-takes-two-words.md)

**Decisions of this day**

- [chips Runs No Test](../../docs/epics/take-verdicts/decisions/DD-chips-runs-no-test.md)
- [The Report Is Cucumber
  Messages](../../docs/epics/take-verdicts/decisions/DD-report-is-cucumber-messages.md)
- [serde_json Reads the
  Report](../../docs/epics/take-verdicts/decisions/DD-serde-json-reads-the-report.md)
