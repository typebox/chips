---
id: DD-gate-question-gets-what-the-gate-read
title: A Gate Question Gets What the Gate Read
---
The hook for a gate question grows. Besides the folder, the ids and the date of today, it gets the
fingerprint of each requirement and the bytes of `<signers>`. When chips cannot read `<signers>`,
these bytes are empty. When the list has a wrong form, the gate question says nothing about it. In
both cases the full gate has the line for the list, and there is no answer.

The gate question for the approvals also needs the tests. The full gate does not know them. So the
build gives it a list of the parts that find tests, in `main.rs`.

**Why:** chips opens each file one time. A gate question that opens `<signers>` again can see other
bytes than the gate did. A new language for tests needs two names in `main.rs`: its command, and its
part that finds the tests. When somebody forgets the second one, the approvals say nothing about
those tests, and nothing warns. The question of day 30 then says that they are not there.
