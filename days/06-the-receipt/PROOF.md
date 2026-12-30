# The proof of day 6

**What must be true:** what chips reads from a line of evidence is exactly what chips wrote there.

**What it needs from the build.** `chips-core` must have this function next to `evidence_line` of
day 5. The command reads each of the six lines with it:

```rust
/// Reads one line of an item of evidence at the start of `text`. It returns the value, and the text
/// after the line.
///
/// It returns a value only when `evidence_line` writes exactly these bytes for this `name` and this
/// value. So it returns `None` for another name, for a value that a title cannot be, and for a line
/// that has no `\n` at its end. There is no other reason.
pub fn evidence_value<'a>(name: &[u8], text: &'a [u8]) -> Option<(&'a [u8], &'a [u8])>
```

Write it with plain loops, one byte at a time. The proof tool cannot follow a `Vec` that grows, a
chain of iterators or `split` in a useful time. The text can hold bytes that are not UTF-8, because
the proof tries all bytes. A value that is not UTF-8 is like each other value: the function accepts
it when `evidence_line` accepts it. The function never crashes. The command checks for UTF-8 before
it calls the function.

**What the proof tool shows:**

- `read_then_write`: take each text of 0 to 24 bytes. When `evidence_value` accepts its first line,
  `evidence_line` writes the same bytes again from the value. The rest is all the text after these
  bytes.
- `write_then_read`: take each value of 0 to 16 bytes, and up to 6 bytes of any text after its line.
  When `evidence_line` accepts the value, `evidence_value` finds this value and this text again.

The name is `ab` in both. It is short, so that the text has room for more than one line.

**Why that is enough.** The command reads the six lines in a fixed order, and each time it goes on
with the rest. At the end the rest must be empty. So the file is exactly six lines that chips can
write, one after the other. The proof tool shows this only for short lines and a short name. The
rest is an argument in words: the loops do the same for each length. The cases and random files test
the full lines, and the code that joins the steps.

**What the proof does not cover:** longer lines and the real names. It also does not cover the form
of the id, of the fingerprints and of the verdict, or the comparison with the files. The cases and
random files test them.

**Run it**, on Linux or macOS with Kani 0.69.0:

```sh
cd days/06-the-receipt/proof
cargo kani
```

A proof that cannot fail says nothing. So the judge also plants mistakes in a copy of the function,
and the proof must fail for each one.
