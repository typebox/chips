# The plan of days

**Status: proposed.** Only day 0 is built. The order can change.

Each day needs only days before it. "Judge" is the outside tool that says whether chips is right.
A day marked **Open** waits for a decision, listed at the end.

- **Days 1 to 8** build the core. After day 8 the core is complete.
- **Day 9** is the first day whose evidence chips records itself, with the build of day 8.
- **Days 9 to 25** are plugins. Each one can be left out of a build.

---

## Part 1: the core

### Day 1. The fingerprint of a file
You learn how a short number can stand for a whole file, and why one changed byte changes all of it.
- **Rule:** `chips hash <file>` prints the SHA-256 of the exact bytes of the file.
- **Cases:** an empty file; the text `abc`, with its published answer; one changed byte; Windows line ends; a missing file ends with 3.
- **Judge:** `sha256sum`, and the published test values.
- **Needs:** day 0. **Open:** A.

### Day 2. One fingerprint for many files
You learn why a list must have one order and one form before you hash it.
- **Rule:** the fingerprint of a set of files depends on their names and bytes, and not on the order in which you name them.
- **Cases:** two orders give one answer; a renamed file changes it; two files that swap their content change it; one file named two times is refused.
- **Judge:** `sha256sum` over the list, made by hand.
- **Needs:** day 1.

### Day 3. Is this signature good?
You learn that a signature ties a person to exact bytes, and that chips never needs the private key. You sign with `ssh-keygen`. chips only checks.
- **Rule:** `chips verify` says yes only when a listed person signed exactly these bytes for exactly this purpose.
- **Cases:** a good signature; one changed byte; a signer who is not listed; a signature made for another purpose; an unreadable signature ends with 3, not 1.
- **Judge:** `ssh-keygen -Y verify`.
- **Needs:** day 1.

### Day 4. Read a requirement
You learn what chips asks of a document: an id, a title, and a sentence that can be true or false.
- **Rule:** a document without exactly one id is refused, and the message names the file.
- **Cases:** a good document; no id; two ids; a header that does not end; text after the header that looks like a header.
- **Judge:** the cases, with answers written by a person.
- **Needs:** day 0. **Open:** B.

### Day 5. An item of evidence
You learn that a verdict means nothing without its source.
- **Rule:** an item of evidence names the tool, its version, the verdict, the requirement and the build. With one of them missing it is not evidence.
- **Cases:** a full item; each field missing in turn; a verdict that is not `pass` or `fail`; a value with a line break in it.
- **Judge:** the cases, with answers written by a person.
- **Needs:** days 1 and 4.

### Day 6. The receipt
You learn to tie three things together: what was asked, what was shown, and the exact build.
- **Rule:** a receipt holds the fingerprint of the requirement, the evidence and the fingerprint of the build. The same input always gives the same bytes.
- **Cases:** two runs give the same bytes; evidence for another requirement is refused; evidence for another build is refused; evidence that says `fail` gives no receipt.
- **Judge:** `sha256sum` for each fingerprint in the receipt.
- **Needs:** days 2, 4 and 5. **Open:** C.

### Day 7. Sign the receipt
You learn why the signed bytes and the stored bytes must be the same bytes.
- **Rule:** the signature covers the full receipt. chips shows a person what they sign, and never asks for the key.
- **Cases:** a signed receipt passes; a changed verdict fails; a signature moved from another receipt fails.
- **Judge:** `ssh-keygen -Y verify` on the stored file.
- **Needs:** days 3 and 6.

### Day 8. Does it still hold?
You learn the question that chips exists for: is this still true today?
- **Rule:** chips says yes only when the requirement, the build and the signature all still agree with the receipt. When one does not, it names which.
- **Cases:** nothing changed; the requirement changed; the build changed; the signer was removed; two things changed and both are named.
- **Judge:** the tools of days 1 and 3, run by hand on one full example.
- **Needs:** day 7.

**The core is complete.** Stop here. A person reads all of it, and the outside checks run on all of it, before day 9 starts. An error here is carried forward by each later day.

---

## Part 2: a whole repository

### Day 9. Find each requirement *(first day that chips records)*
You learn to walk a folder and give the same answer on each computer.
- **Rule:** each document below `docs/` is found one time. Two documents with one id are an error.
- **Cases:** nested folders; a duplicate id names both files; an ignored folder; an empty repository is not a pass.
- **Needs:** days 4 and 8.

### Day 10. The lock
You learn to keep one record for each requirement, in files that Git can merge.
- **Rule:** one file for each requirement. A save with no change writes no byte.
- **Cases:** two saves; a deleted requirement; a damaged record is named and is never skipped.
- **Needs:** days 6 and 9.

### Day 11. Find the test of a requirement
You learn to tie a test to a requirement with a tag that a person can see. Gherkin comes first, because everyone can read it.
- **Rule:** a tag on a scenario names the requirement that it proves. A tag that names nothing is an error.
- **Cases:** a tagged scenario; a tag on the whole feature; an unknown id; a tag inside a comment.
- **Needs:** day 9.

### Day 12. Read the result of a test run
You learn to take a verdict from a test runner, and not to run the tests yourself.
- **Rule:** a requirement has the verdict `pass` only when each of its tests ran and passed. A skipped test is not a pass.
- **Cases:** all pass; one fails; one is skipped; one is missing from the report; an empty report.
- **Needs:** days 5 and 11.

### Day 13. The gate
You learn to turn all of this into one yes or no for a pipeline. The hook grows here: a plugin can now add findings.
- **Rule:** each requirement has a receipt that still holds, or the gate says no. The gate uses no AI and no network.
- **Cases:** all good; no evidence; an old receipt; an empty repository; the same findings in the same order each time.
- **Needs:** days 8, 10 and 12.

---

## Part 3: more languages

### Day 14. Rust tests
- **Rule:** a tag in Rust code is found by reading the code as code, and not as text.
- **Cases:** a tag on a test; a tag in a string; a tag in a comment.
- **Needs:** day 11.

### Day 15. .NET tests
- **Rule:** the same rule for C# attributes.
- **Cases:** the same cases as day 14, with constants as ids.
- **Needs:** day 11.

### Day 16. Python tests
- **Rule:** the same rule for pytest markers.
- **Cases:** the same cases as day 14, with a marker on a class.
- **Needs:** day 11.

---

## Part 4: when the answer is "not yet"

### Day 17. The waiver
You learn to say "we know, and we accept it until this date".
- **Rule:** a waiver names one requirement, a reason and a last day. It ends when that day is past, or when the requirement changes.
- **Cases:** a good one; the last day itself; the day after; a changed requirement; no reason.
- **Needs:** day 13.

### Day 18. The debt
You learn the difference between "we did not check" and "we shipped less than we promised".
- **Rule:** a debt names what is owed and when it is due. A debt past its date stops the gate.
- **Cases:** before the date; after it; a debt for a requirement that is gone.
- **Needs:** day 17.

### Day 19. The approval
You learn that a person says yes to exact text, and that a new text needs a new yes.
- **Rule:** an approval ends when the requirement or one of its tests changes.
- **Cases:** a good approval; a changed document; a changed test; an approval copied from another requirement.
- **Needs:** days 7 and 13.

---

## Part 5: from the test to the code

### Day 20. Which lines does a test run?
You learn to read a coverage report and keep only the part that matters.
- **Rule:** the trace of a requirement names each file that its tests ran, the lines, and the fingerprint of the file.
- **Cases:** one test; two tests that share a file; a file that changed after the run makes the trace old.
- **Needs:** days 1 and 12.

### Day 21. What does this change touch?
- **Rule:** for a diff, chips names each requirement whose tests run a changed line, with no test run.
- **Cases:** a changed line; a line that no test runs; a moved line; an old trace is said to be old.
- **Needs:** day 20.

### Day 22. Ask the graph
- **Rule:** for a file and a line, chips gives the requirements, the tests and the code behind it, as JSON.
- **Cases:** a known line; an unknown file; the same JSON on each computer.
- **Needs:** day 21.

---

## Part 6: a second reader

### Day 23. Ask a model
You learn to call an AI model and keep an exact record of what was asked and answered. The cases use a false server, so they cost nothing.
- **Rule:** an answer that has no record is not used.
- **Cases:** a good answer; a refused call; a record that cannot be written; an answer that is not in the asked form.
- **Needs:** day 0.

### Day 24. The audit
You learn to use a model as a reader that raises questions. It never opens the gate.
- **Rule:** the model compares the requirement, the tests and the code. Its finding is a flag for a person. No answer of a model changes the gate from no to yes.
- **Cases:** a planted error is flagged; a model that says "all good" does not open the gate; a changed requirement needs a new audit.
- **Needs:** days 19, 20 and 23.

### Day 25. chips checks chips
You learn to read the whole chain, from the hash of day 1 to this build.
- **Rule:** the gate of the build of day 24 passes on this repository, and a person can check each receipt with only `sha256sum` and `ssh-keygen`.
- **Cases:** the full chain; one broken link anywhere in it is found and named.
- **Needs:** each day before it.

---

## After day 25

More plugins, in no order yet: a list of checks for a pipeline, a map of the code as pages, probes
of a running service, notes for AI agents, a warning for a decision that already exists, and a
command that moves a repository from an older chips.

## Open decisions

- **A. Where does SHA-256 come from?** Proposed: the crate `sha2`, as the one dependency of day 1.
  Our own hash code would be more to trust, not less.
- **B. What does an id look like?** Proposed: a short name that says the rule, such as
  `RQ-lock-one-file-each`, which is also the file name. The other choice is a number.
- **C. What form does the receipt have?** Proposed: plain `name: value` lines, so that the core
  needs no JSON reader and the file that you sign is the file that you read. The older chips keeps
  JSON.
