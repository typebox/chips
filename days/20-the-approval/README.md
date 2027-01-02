# Day 20: the approval

Ana owns the building. She read the requirement "The fire exit opens from the inside", she read its
test, and she said yes.

In May, somebody changes the test. Now it only checks that the fire exit has a handle. The test
passes, and there is a new receipt with a good signature. The gate says yes.

But Ana said yes to another text. Nobody asked her again.

**Your task**

- An **approval** is a file in which a person says yes to the exact text of a requirement and its
  tests. Its path is `chips.approvals/<id>.txt` in `<folder>`, and it has these four lines:

  ```text
  approval: 1
  requirement: RQ-fire-exit
  requirement-sha256: 34736cc74d3c47d49bac78eb6a54d825635cef60c8962ce1ac8530f52f3df15e
  tests-sha256: 37b366be09b1521873fdf0621223a9c3970a2a2c4b0acdb5fc996ec8d7e38ba0
  ```

- Its signature is in `chips.approvals/<id>.txt.sig`, with the purpose `chips-approval`.
- **A new command:** `chips approval <folder> <id>` prints these four lines for the files of today,
  and ends with 0. It signs nothing and writes no file. A person reads the requirement and the
  tests, and then signs the text with their own tool.
- **The full gate asks one more question.** When there is a folder `chips.approvals`, each
  requirement needs an approval that is still true. When there is no such folder, `chips full-gate`
  does what it did on day 19. The older gates do not change.

**The two fingerprints**

`requirement-sha256` is the fingerprint of the file of the requirement, as in a receipt.

`tests-sha256` comes from day 2. Take each file that holds a test of this requirement, as days 11,
15, 16 and 17 find them. Make one list of all these files, in the form of `chips hash-list`. Each
file is in the list one time, also when it holds many tests. Its name is its path in `<folder>`,
with `/`. The fingerprint of that list is `tests-sha256`:

```text
<fingerprint of the file>  crates/door/src/lib.rs
<fingerprint of the file>  features/fire-exit.feature
```

A requirement with no test has an empty list. Its `tests-sha256` is the fingerprint of no bytes.

**What the full gate says**

- **Yes:** the lines are those of day 19. With the folder `chips.approvals`, each requirement has
  one more line, after the line of its debt:

  ```text
  RQ-fire-exit  ana
  RQ-fire-exit  debt until 2027-06-30: the door also opens from the outside
  RQ-fire-exit  approved by ben@example.com
  ```

- **No:** it ends with 1, and standard output stays empty. These lines come after those of day 19
  for the same requirement:

  ```text
  RQ-back-door: approval: nobody approved this requirement
  RQ-fire-exit: approval-requirement: the requirement changed after the approval
  RQ-fire-exit: approval-tests: the tests changed after the approval
  RQ-fire-exit: approval-signature: there is no signature next to the approval
  ```

- `approval-signature` is also for a signature of a person who is not in the list, for another
  purpose, or for other bytes. One requirement can have the last three together, in this order. The
  words of a reason are your own.
- A waiver does not help here. It says that evidence is missing, and not that a person read the
  text.

**When there is no answer**

- **The command line of `chips approval`:** another number of words ends with 2. So does an `<id>`
  that does not have the form of an id, with one line that starts with `id: `.
  `chips approval --help` shows the usage and ends with 0.
- **Then the documents.** When `chips find` has no list, chips gives only its messages. When `<id>`
  is not in the list, `chips approval` ends with 3, and its one line starts with `<id>: `.
- **Then the tests.** Each of the four commands that find tests can refuse a file. Then there is no
  answer. chips gives the lines of the commands in this order: `chips tests`, `chips rust-tests`,
  `chips dotnet-tests`, `chips python-tests`. It does not matter which requirement the unclear file
  is for. Two commands can refuse the same path: a folder, a link or an unclear name. Then only the
  line of the first command stays, also when your reasons have different words.
- A test file with a `\` in its path has no clear place in a list, so chips refuses it too. It does
  this only when the four commands refuse nothing. Sort these lines by path, for all languages
  together.
- **The full gate** of this day reads the tests only when there is a folder `chips.approvals`. A
  link, a file or a name with a capital in its place counts as the folder here.
- **The files in `chips.approvals`** have the rules of day 18 for a waiver and its signature. So an
  approval with a wrong form is wrong, and so is a signature with a wrong form. Each one has its own
  line, and chips ends with 3. The lines for this folder come directly after those for the debts.
  Then come the lines for the tests, and the rest is as on day 19.

**If you write in Rust**

The approval is a crate of its own, `chips-approvals`. It has a command and a gate question. Three
things change in older crates, and their cases must still pass:

- **The hook.** A gate question now also gets the fingerprint of each requirement and the bytes of
  `<signers>`. Put all that it gets in one struct, so that the next day can add to it.
- **The four plugins that find tests.** Each one looks for the requirements and then for the tests.
  Cut each one in two parts, so that the approvals can give the requirements to the second part.
  That part has read each file with a test already, so let it give the bytes too.
- **The build.** It gives the approvals the list of these four plugins, in `main.rs`.
  `chips-approvals` does not know their names.

Why so much work? chips opens each file one time. When it opens a file again, somebody can change it
between the two. [A Gate Question Gets What the Gate
Read](../../docs/epics/approval/decisions/DD-gate-question-gets-what-the-gate-read.md) has the
decision.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash. You need the files of days 3,
6, 7, 10, 11, 13 and 19. Run the commands of those days first. The first line here deletes the tests
that days 15 to 17 made in this folder, because the check expects one file with a test:

```sh
rm -f src/lib.rs tests/Rq.cs tests/T.cs tests/test_door.py
id=RQ-one-door
approval=chips.approvals/$id.txt
mkdir -p chips.approvals
chips full-gate . app signers 2027-06-30
chips approval . $id > $approval
chips tests .                                       # which files have a test of it?
chips rust-tests .
chips dotnet-tests .
chips python-tests .
cat docs/requirements/$id.md features/house.feature # read them
chips approval . $id | cmp - $approval && echo same # nothing changed while you read
ssh-keygen -Y sign -f my_key -n chips-approval $approval
chips full-gate . app signers 2027-06-30
echo '# a new line' >> features/house.feature
chips full-gate . app signers 2027-06-30
```

The first answer is a no, because nobody approved the requirement. The second one is a yes with
`approved by ana`. After the new line in the test, it is a no again.

This makes the two fingerprints with no chips. Compare them with what `chips approval` prints now:

```sh
sha256sum docs/requirements/$id.md
sha256sum --text features/house.feature | sha256sum
chips approval . $id
```

The cases for links, pipes, a full disk and some strange names run only on Linux. No case shows how
often chips opens a file, or that it does not ask the clock. So check them yourself.

## New today: a yes to exact text

**Read the files, and not the fingerprints.** `chips approval` prints two numbers, and nobody can
read a number. When you sign without reading, the approval is true and worth nothing. So find the
tests with the four commands, and open the requirement and each test. Then ask: would I see it if
this test was wrong?

**An approval is no receipt.** The receipt says: "This tool gave a pass for this requirement and
this build." A person types that, and signs it. The approval says: "I say yes to the exact text of
this promise and of its test files." There can be no test file at all. A new build needs new
receipts, but no new approval.

**Small files help.** chips counts the whole file. When one file holds the tests of ten
requirements, one change ends ten approvals. So give each requirement a file of its own.

**What an approval does not see.** The list has only the files with a tag.

- The steps of a scenario are code in another file, and so are the helpers of a test. Somebody can
  make them weaker, and no approval ends.
- In C#, the id of a tag can be a constant in another file. Somebody can exchange two constants, and
  no approval ends.
- A test with no tag, or in a folder that chips does not read, is not in the list. When chips finds
  no test at all, `tests-sha256` starts with `e3b0c442`. You can approve that too, so look for it.

Look at all of these in the review. [An Approval Counts the Whole
File](../../docs/epics/approval/decisions/DD-approval-counts-the-whole-file.md) says why.

**Who can approve?** Each person in the list of signers can. The list does not say who may approve
and who may only sign receipts. So the author of a change can also approve it. The full gate prints
the names, and a person must look at them.

**Ways around it.** A person can delete the folder `chips.approvals`, or give it a name such as
`chips.old-approvals`. Then the full gate asks no more, and the lines with `approved by` are gone.
Look for them before a release. An approval has no date, so an old one is good again when the old
requirement and the old tests come back. And a person can add a key to the list of signers, so look
at each change of that list.

**Give each computer the same bytes.** On Windows, Git can change the line ends of a test file, and
then the approval ends. As on day 10, put lines in the file `.gitattributes`. This is an example for
tests in Gherkin:

```text
features/** text eol=lf
chips.approvals/** -text -merge
```

**New words:** [approval](../../docs/dictionary/approval.md)

**The idea behind it:** [dependency](../../docs/concepts/dependency.md)

**Requirements of this day**

- [Common Tools Give the Same
  Approval](../../docs/epics/approval/requirements/RQ-approval-agrees-with-common-tools.md)
- [The Fingerprint of the Tests Counts Each File with a
  Test](../../docs/epics/approval/requirements/RQ-approval-counts-each-file-with-a-test.md)
- [An Approval Ends When the Requirement or a Test
  Changes](../../docs/epics/approval/requirements/RQ-approval-ends-with-its-texts.md)
- [The Folder of the Approvals Has the Rules of the
  Lock](../../docs/epics/approval/requirements/RQ-approval-folder-has-the-rules-of-the-lock.md)
- [There Is No Answer About Approvals for Unclear
  Files](../../docs/epics/approval/requirements/RQ-approval-has-no-answer-for-unclear-files.md)
- [An Approval Has One Form](../../docs/epics/approval/requirements/RQ-approval-has-one-form.md)
- [Each Requirement Needs an Approval When the Folder Is
  There](../../docs/epics/approval/requirements/RQ-approval-is-for-each-requirement.md)
- [A Yes Shows Each
  Approval](../../docs/epics/approval/requirements/RQ-approval-is-shown-in-a-yes.md)
- [An Approval Needs Its Own
  Signature](../../docs/epics/approval/requirements/RQ-approval-needs-its-own-signature.md)
- [The Command Takes a Folder and an
  Id](../../docs/epics/approval/requirements/RQ-approval-takes-a-folder-and-an-id.md)

**Decisions of this day**

- [An Approval Counts the Whole
  File](../../docs/epics/approval/decisions/DD-approval-counts-the-whole-file.md)
- [Approvals Start with the
  Folder](../../docs/epics/approval/decisions/DD-approvals-start-with-the-folder.md)
- [A Gate Question Gets What the Gate
  Read](../../docs/epics/approval/decisions/DD-gate-question-gets-what-the-gate-read.md)
