# Day 3: is this signature good?

On day 1 you gave a file a fingerprint. When the fingerprint agrees, the file did not change. But
who says that this was the right file at the start? A fingerprint has no name on it.

A **signature** does. A person has a **key** in two parts. With the private part they sign, and they
show it to nobody. With the public part, each other person can check. Change one byte of the file,
and the signature is not good any more.

A signature alone says too little. Ana signs a file to say "I read this". Somebody takes that
signature and says "Look, Ana released this". So an SSH signature has a **purpose** in the signed
bytes, one word such as `release`. And anyone can make a key and write "Ana" on it, so you need your
own list of the people that you trust: the **signers**.

You sign with `ssh-keygen`, which most systems have. chips only checks.

```sh
ssh-keygen -t ed25519 -f my_key                      # makes the key, one time
ssh-keygen -Y sign -f my_key -n release note.txt     # writes note.txt.sig
```

**Your task**

- `chips verify <file> <signature> <signers> <purpose>` answers one question. Did a person in the
  list sign exactly these bytes for exactly this purpose?
- Yes: it prints the name of the person as the list has it, and one line end. It ends with 0.
- No: it ends with 1. Standard output stays empty, and standard error says a reason. Other bytes,
  another purpose, a key that is not in the list and a forged signature are all "no".
- When chips cannot read one of the three files, there is no answer. It ends with 3, and standard
  error names that file. "Cannot read" also means that the signature or the list does not have the
  form below. This comes first: chips reads all three before it says yes or no.
- The three files must be regular files, or links to them, as on day 1.
- The size of the signed file does not matter. For a file of 1 GiB, chips uses less than 64 MiB of
  memory.
- A signature file or a list of more than 1 MiB is one that chips cannot read. A stranger can send
  you a signature file.
- With another number of words, or an empty purpose, the command line is wrong. It ends with 2, and
  standard error shows `chips verify <file> <signature> <signers> <purpose>`.
- `chips verify --help` shows the same line on standard output and ends with 0.

**The signature file**

It has a first line, one or more lines of base64, and a last line. A line of base64 can have any
length, but it is not empty. The line ends are those of Unix or of Windows, and the last one can be
missing. Nothing else is in the file.

```text
-----BEGIN SSH SIGNATURE-----
U1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg...
-----END SSH SIGNATURE-----
```

Take away the first and the last line, put the other lines together, and undo the base64. Base64 has
one or two `=` at the end when it needs them, and its unused bits are 0. When this is different,
chips cannot read the file.

Then you have these bytes. A *text* is its length in four bytes, the largest first, and then so many
bytes.

| Part | What must be there |
|---|---|
| 6 bytes | `SSHSIG` |
| 4 bytes | The version, 1 |
| text | The public key. In it are two texts: `ssh-ed25519`, and the 32 bytes of the key. |
| text | The purpose |
| text | Reserved. It must be empty. |
| text | The hash name, `sha256` or `sha512` |
| text | The signature. In it are two texts: `ssh-ed25519`, and 64 bytes. |

The person did not sign the file itself. They signed these bytes: `SSHSIG`, then the purpose, the
reserved part, the hash name and the hash of the file, each one as a text. The hash of the file is
32 bytes for `sha256` and 64 bytes for `sha512`.

No byte is left over, at the end or inside a text. Some signatures are good for one library and bad
for another. chips takes the strict side, as `ssh-keygen` does.

**The list of signers**

```text
# the people who can release
ana ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI... laptop
ben@example.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI...
```

Each line has a name, `ssh-ed25519`, the key in base64, and then a comment or nothing. The key in
base64 has the same two texts as the public key in the table above. Spaces or tabs are between the
parts. They can also be at the start and the end of a line. A line with nothing else in it, or with
`#` as its first other character, has no meaning. The list is UTF-8, with the line ends of Unix or
of Windows.

A name has only letters from `a` to `z` and `A` to `Z`, digits, and `.` `_` `-` `+` `@`. When one
line is different, or when one key is there two times, chips refuses the full list. One person can
have two keys, on two lines.

**Check it with a tool that knows nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`, and
how to make the folder for these commands. On Windows, use Git Bash.

Make a file, a practice key and a signature. The name `ana` in the list stands for you. When
`ssh-keygen` asks for a passphrase, press Enter, because this key is only for practice:

```sh
echo "a note" > note.txt
ssh-keygen -t ed25519 -f my_key
ssh-keygen -Y sign -f my_key -n release note.txt
echo "ana $(cut -d ' ' -f 1,2 my_key.pub)" > signers
```

Then ask both tools:

```sh
chips verify note.txt note.txt.sig signers release
ssh-keygen -Y verify -f signers -I ana -n release -s note.txt.sig < note.txt
```

`ssh-keygen` takes more than chips does, such as text after the signature. That is fine. But when it
says no, chips must never say yes.

Some things have no case: large files, the reason for a "no", and random changes to a good
signature. So check them yourself.

## New today: a requirement about the judge

Until today, each requirement said what chips does. One of today compares chips with its judge:
[chips Never Says Yes When ssh-keygen Says
No](../../docs/epics/signature/requirements/RQ-verify-is-never-weaker-than-ssh-keygen.md).

There are two kinds of error. When chips says no to a good signature, somebody loses an hour and
asks why. When chips says yes to a bad one, nobody asks. So the requirement is strict in one
direction only. Read its lenses, and look for this difference on each later day.

**New words:** [key](../../docs/dictionary/key.md), [purpose](../../docs/dictionary/purpose.md),
[signature](../../docs/dictionary/signature.md), [signer](../../docs/dictionary/signer.md)

**The ideas behind it:** [yes, no and unknown](../../docs/concepts/yes-no-unknown.md), [public key
signature](../../docs/concepts/public-key-signature.md)

**Requirements of this day**

- [chips Never Takes a Private
  Key](../../docs/epics/signature/requirements/RQ-chips-never-takes-a-private-key.md)
- [The List of Signers Has One
  Form](../../docs/epics/signature/requirements/RQ-signers-list-has-one-form.md)
- [chips Never Says Yes When ssh-keygen Says
  No](../../docs/epics/signature/requirements/RQ-verify-is-never-weaker-than-ssh-keygen.md)
- [A Signed File Can Be
  Large](../../docs/epics/signature/requirements/RQ-verify-memory-stays-small.md)
- [A Yes Needs the Bytes, the Purpose and the
  Person](../../docs/epics/signature/requirements/RQ-verify-needs-all-three.md)
- [A Yes Names the Person](../../docs/epics/signature/requirements/RQ-verify-says-who-signed.md)
- [Verify Takes Four Words](../../docs/epics/signature/requirements/RQ-verify-takes-four-words.md)
- [A Signature File Has One Clear
  Signature](../../docs/epics/signature/requirements/RQ-verify-takes-one-clear-signature.md)

**Decisions of this day**

- [The Crate ed25519-dalek Checks
  Signatures](../../docs/epics/signature/decisions/DD-ed25519-dalek-checks-signatures.md)
- [Only Ed25519 Keys](../../docs/epics/signature/decisions/DD-only-ed25519-keys.md)
- [Signatures Are SSH
  Signatures](../../docs/epics/signature/decisions/DD-signatures-are-ssh-signatures.md)
