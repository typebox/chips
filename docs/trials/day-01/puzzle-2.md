# Day 1: the fingerprint of a file

You have a file. Next week somebody gives you a file with the same name. Is it the same file?

You could keep a full copy and compare each byte. There is a shorter way. A **hash** reads all the
bytes of a file and gives a short number, the fingerprint. The same bytes always give the same
fingerprint. Change one byte, and the fingerprint is a different one from start to end. Nobody
knows a way to make two files with the same SHA-256 fingerprint.

The word to watch is *bytes*. Two files can look the same on your screen and not be the same: one
can end its lines the Windows way and the other the Unix way. chips does not tidy a file before it
reads it. A fingerprint of a tidied copy is not a fingerprint of your file.

**Your task**

- `chips hash <file>` prints the SHA-256 of the exact bytes of the file: 64 characters, `0` to `9`
  and `a` to `f`, and then one line end. It prints nothing else, and it ends with 0.
- When chips cannot read the file, there is no answer. It ends with 3, the message on standard
  error names the file, and standard output stays empty. A folder is not a file.
- The size of the file does not matter. For a file of 1 GiB, chips uses less than 64 MiB of memory.
- With no file, or with more than one, the command line is wrong. It ends with 2, and standard
  error shows `chips hash <file>`.

**Check it with a tool that knows nothing about chips**

```sh
sha256sum file.txt
```

No case holds a file of 1 GiB, because it would make this repository large. The judge makes one and
measures the memory.

The answer for the text `abc` was published with the standard (FIPS 180). It starts with
`ba7816bf`.
