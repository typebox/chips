# The proof of day 4

**What must be true:** no document, however broken, makes the reader crash, and no wrong id passes.

The proof tool cannot follow a full document in a useful time. So the reader has two small steps,
and the tool looks at each one alone.

**What it needs from the build.** `chips-core` must have these, and the command reads each document
with them:

```rust
/// The first line of `text` without its line end, and the text after that line end.
///
/// A line ends with `\n` or with `\r\n`, and the last line can have no line end. A `\r` in another
/// place is a part of the line. It returns `None` only for an empty text.
pub fn next_line(text: &[u8]) -> Option<(&[u8], &[u8])>

/// What a line of the header says.
pub enum HeaderLine<'a> {
    /// The id, without `id: `.
    Id(&'a [u8]),
    /// The title, without `title: `.
    Title(&'a [u8]),
}

/// Reads one line of the header, without its line end. It returns `None` when the line is not
/// `id: ` with a good id, or `title: ` with a good title.
pub fn header_line(line: &[u8]) -> Option<HeaderLine<'_>>
```

Write both with plain loops, one byte at a time. The proof tool cannot follow a `Vec` that grows, a
chain of iterators, or the search functions of the standard library in a useful time. A line can
hold bytes that are not UTF-8, because the proof tries all bytes. Then the two functions can accept
or refuse the line, but they never crash.

**What the proof tool shows**, for each text and each line of 0 to 32 bytes:

- `lines`: `next_line` gives the first line and the rest. It loses no byte but the line end, and the
  rest is always shorter than the text.
- `ids`: `header_line` accepts a line that starts with `id: ` exactly when the id has the right
  form.
- `header_lines`: `header_line` has a result for each line. A value that it gives is all the text
  after `id: ` or `title: `. It is not empty, and it has no byte below 32 and no byte 127 in it.

**Why that is enough for the header.** The reader takes one line after the other with `next_line`.
Each step makes the text shorter, so the reader comes to an end. This is an argument in words. The
proof tool did not check it, and it did not check the code that joins the steps.

**What the proof does not cover:** longer lines, the other limits of a title, the number of ids, and
the text after the header. The cases and random documents test them.

**Run it**, on Linux or macOS with Kani 0.69.0:

```sh
cd days/04-read-a-requirement/proof
cargo kani
```

A proof that cannot fail says nothing. So the judge also plants mistakes in a copy of the two
functions, and the proof must fail for each one.
