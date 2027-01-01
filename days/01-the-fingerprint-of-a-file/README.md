# Day 1: the fingerprint of a file

You have a file. Next week somebody gives you a file with the same name. Is it the same file?

You could keep a full copy and compare each byte. There is a shorter way. To **hash** a file is to
read all its bytes and make one short number, the **fingerprint**. The same bytes always give the
same fingerprint. Change one byte, and the fingerprint is a different one from start to end. Nobody
knows a way to make two files with the same SHA-256 fingerprint.

The word to watch is *bytes*. Two files can look the same on your screen and not be the same. One
can have the line ends of Windows, and the other the line ends of Unix. chips does not tidy a file
before it reads it. A fingerprint of a tidied copy is not a fingerprint of your file.

**Your task**

- `chips hash <file>` prints the SHA-256 of the exact bytes of the file: 64 characters, `0` to `9`
  and `a` to `f`, and then one line end. It prints nothing else, and it ends with 0.
- When chips cannot read the file, there is no answer. It ends with 3, the message on standard error
  names the file, and standard output stays empty.
- chips reads only a regular file, or a link to one. A folder, a device and a pipe have no fixed
  bytes, and some of them never end. For each of them there is no answer: it ends with 3, at once,
  and does not wait for data.
- The size of the file does not matter. For a file of 1 GiB, chips uses less than 64 MiB of memory.
- `chips hash --help` shows `chips hash <file>` on standard output and ends with 0. A file with the
  name `--help` is `./--help`.
- With no file, or with more than one, the command line is wrong. It ends with 2, and standard error
  shows `chips hash <file>`.

**Check it with a tool that knows nothing about chips**

On Windows, use Git Bash for this:

```sh
sha256sum file.txt
```

Some cases need a pipe, a device or a full disk, so they run only on Linux. The pipeline runs them
too. A file of 1 GiB has no case, because it would make this repository large. So make one, and
check your program yourself.

The standard (FIPS 180) gives the answer for the text `abc`. It starts with `ba7816bf`.

## New today: one word for one meaning

People also call a fingerprint a hash, a checksum or a digest. When a requirement uses all four
words, a reader asks if they are four things.

So chips has a [dictionary](../../docs/dictionary/README.md). Each special word has one meaning, and
each meaning has one word. A term also says which words we do not use for it. The words of day 0 are
there too. Each day adds only its own new words.

We also keep our sentences short and simple. The decision below says which standard we follow.

**New words:** [fingerprint](../../docs/dictionary/fingerprint.md),
[hash](../../docs/dictionary/hash.md), [line end](../../docs/dictionary/line-end.md)

**The ideas behind it:** [interface](../../docs/concepts/interface.md), [hash
function](../../docs/concepts/hash-function.md), [stream](../../docs/concepts/stream.md)

**Requirements of this day**

- [Lost Output Is No
  Answer](../../docs/epics/command-line/requirements/RQ-lost-output-is-no-answer.md)
- [A Fingerprint Is the SHA-256 of the Exact
  Bytes](../../docs/epics/file-fingerprint/requirements/RQ-hash-is-exact-bytes.md)
- [Hash Takes One File](../../docs/epics/file-fingerprint/requirements/RQ-hash-takes-one-file.md)
- [The Size of a File Does Not
  Matter](../../docs/epics/file-fingerprint/requirements/RQ-memory-stays-small.md)
- [Only a Regular File Has a
  Fingerprint](../../docs/epics/file-fingerprint/requirements/RQ-only-regular-files.md)
- [A File That Cannot Be Read Has No
  Answer](../../docs/epics/file-fingerprint/requirements/RQ-unreadable-file-has-no-answer.md)

**Decisions of this day**

- [SHA-256 Comes From the Crate
  sha2](../../docs/epics/file-fingerprint/decisions/DD-sha2-does-the-hashing.md)
- [Write in Simplified Technical
  English](../../docs/epics/foundations/decisions/DD-write-in-simplified-technical-english.md)
