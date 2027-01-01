# Day 7: sign the receipt

Yesterday chips wrote its first receipt. It says `verdict: pass`. Open it in an editor, change one
character of the build fingerprint, and save it. Is it still a receipt?

It looks like one. chips made the first text, and you made the second, and nobody can see a
difference. A receipt is only as good as the person who stands behind it, and there is no person on
it.

You have the cure since day 3: a **signature**. So today looks easy. Sign the file, check the
signature, done. But there are three texts here, and we speak of them as if they were one:

1. the text that a person **signed**
2. the text that is **stored** in the file
3. the text that somebody **sees** on the screen

When the three are not the same bytes, a signature protects one text while a person believes
another. Today you make sure that chips has only one.

**How a person signs**

chips has no command for this. A signature is the act of a person, with their own tool and their own
key. [Check your program by hand](../README.md#check-your-program-by-hand) says how to start
`chips`, and how to make the folder for these commands. On Windows, use Git Bash. `my_key` and
`signers` are those of day 3, and `evidence.txt` is that of day 6:

```sh
chips receipt door.md app evidence.txt > receipt.txt
cat receipt.txt                                              # read it first
ssh-keygen -Y sign -f my_key -n chips-receipt receipt.txt    # writes receipt.txt.sig
```

On Windows, look at what `>` does. Older versions of PowerShell store other bytes than chips prints.
Then it is not a receipt any more, and chips says so.

Keep the file in a place where only you can write, from the moment you read it until you signed it.

**Your task**

- `chips verify-receipt <receipt> <signature> <signers>` answers one question. Did a person in the
  list sign exactly this receipt, as a receipt?
- "As a receipt" means that the purpose is `chips-receipt`, in these exact letters. A signature for
  another purpose is a "no".
- Yes: it prints the line `signer: <name>`, with the name as the list has it, and then each byte of
  the receipt with no change. It ends with 0. Each line ends with `\n`, also on Windows.

```text
signer: ana
receipt: 1
requirement: RQ-one-door
requirement-sha256: 064bc3ebfc25c5ed1a97015a61e28a4922851a8fac2470125c81a037a50921a3
build-sha256: 221dd9a75970db077b86f8a4b7a3ea9645dad8c532e27f8cae0fbd940674fa0f
verdict: pass
tool: door-test
tool-version: 2.1.0
```

- No: it ends with 1, and standard error says a reason. The reasons are those of day 3: other bytes,
  another purpose, a key that is not in the list, or a forged signature.
- chips accepts only a receipt that `chips receipt` can print, byte for byte. That is the line
  `receipt: 1`, and then six lines of evidence as on day 6. The verdict is `pass`, because a receipt
  with `fail` does not exist. So `fail` is a wrong line 5, and not a check for later. Nothing comes
  after the seventh line. Day 6 has a reader for the six lines: use it again, and do not write a
  second one.
- With other content there is no answer, so chips ends with 3. This is so also when a listed person
  signed that file. chips stops at the first wrong line, and standard error has `<file>:<line>:`, a
  space and a reason. `<file>` is the name as typed. A missing line is wrong at the number that it
  must have. Text after the seventh line has the number 8.
- The receipt is in UTF-8, and it has at most 1 MiB and 11 bytes. chips checks that before it reads
  a line. So a message about it has `<file>:`, a space and a reason, and no line number.
- The signature and the list have the forms and the limits of day 3. When one of them has a wrong
  form, chips ends with 3. It also ends with 3 when it cannot read one of the three files. The
  message names that file. This comes before a "no". When more than one file is wrong, the message
  names at least one of them.
- With another number of words, chips ends with 2 and standard error shows `chips verify-receipt
  <receipt> <signature> <signers>`. `chips verify-receipt --help` shows the same on standard output
  and ends with 0.
- When chips does not end with 0, standard output stays empty.
- chips opens the receipt one time and reads it one time. The next part says why.

**Look one time**

Think of a program that does this:

1. It reads the file and checks the signature. Good.
2. It reads the file again and prints it.

It passes each case of today. Now somebody puts another file there between step 1 and step 2. The
program checked one receipt and shows you a different one, below the name of Ana.

Nobody has to be fast for this. They only have to try often. So read the bytes one time, and use the
same bytes for each check and for the output.

This keeps the bytes the same. It does not protect your eyes. A few characters are invisible, and a
few make the text around them go from right to left. The name of a tool can hold them. When a line
looks strange, look at its bytes.

**Check it with a tool that knows nothing about chips**

```sh
chips verify-receipt receipt.txt receipt.txt.sig signers
ssh-keygen -Y verify -f signers -I ana -n chips-receipt -s receipt.txt.sig < receipt.txt
```

`ssh-keygen` does not know what a receipt is, so it also accepts a signed letter. But when it says
no, chips must never say yes.

Some things have no case: how often chips opens a file, the reason in a message, and random changes.
So check them yourself.

## A requirement that no case can show

The cases look at what goes in and what comes out. A program that looks two times gives the same
output as one that looks one time, until the day when somebody attacks it. So [chips Looks at a
Receipt One Time](../../docs/epics/receipt/requirements/RQ-signed-receipt-is-read-once.md) has a
line that starts with **Check:**. It says who looks, and how.

You saw such lines before, for the memory and for the private key. A requirement without a case is
not a weak one. It is one where you must say who checks it. If nobody can say that, nobody checks
it.

**The ideas behind it:** [check and use](../../docs/concepts/check-and-use.md), [domain
separation](../../docs/concepts/domain-separation.md)

**Requirements of this day**

- [A Signed Receipt Has One
  Purpose](../../docs/epics/receipt/requirements/RQ-signed-receipt-has-one-purpose.md)
- [Only an Exact Receipt
  Counts](../../docs/epics/receipt/requirements/RQ-signed-receipt-is-exact.md)
- [A Signed Receipt Passes ssh-keygen
  Too](../../docs/epics/receipt/requirements/RQ-signed-receipt-is-never-weaker-than-ssh-keygen.md)
- [chips Looks at a Receipt One
  Time](../../docs/epics/receipt/requirements/RQ-signed-receipt-is-read-once.md)
- [A Signed Receipt Needs a Listed
  Person](../../docs/epics/receipt/requirements/RQ-signed-receipt-needs-a-listed-person.md)
- [A Yes Shows Who Signed
  What](../../docs/epics/receipt/requirements/RQ-signed-receipt-shows-what-was-signed.md)
- [Verify Receipt Takes Three
  Words](../../docs/epics/receipt/requirements/RQ-verify-receipt-takes-three-words.md)

**Decisions of this day**

- [A Person Signs With Their Own
  Tool](../../docs/epics/receipt/decisions/DD-person-signs-with-their-own-tool.md)
- [The Signature Has Its Own
  File](../../docs/epics/receipt/decisions/DD-receipt-signature-has-its-own-file.md)
