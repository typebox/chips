# The proof of day 5

**What must be true:** no value can add a line to an item of evidence, or change another line of it.

**What it needs from the build.** `chips-core` must have this function, and the command makes each
of the six lines with it:

```rust
/// Writes one line of an item of evidence at the start of `line`, and returns its length in bytes.
///
/// The line is the `name`, a colon, a space, the `value` and a `\n`. The name is taken as it is. It
/// returns `None` for a value that a title cannot be, as `RQ-yaml-reads-the-same-header` says, and
/// also when `line` is shorter than the line. There is no other reason. The caller gives a `line`
/// of at least `name.len() + value.len() + 3` bytes.
pub fn evidence_line(name: &[u8], value: &[u8], line: &mut [u8]) -> Option<usize>
```

Write it with plain loops, one byte at a time. The check of a title from day 4 is already in that
form, so use it again. The proof tool cannot follow a `Vec` that grows, a chain of iterators or
`contains` in a useful time. A value can hold bytes that are not UTF-8, because the proof tries all
bytes. Then the function can accept or refuse the value, but it never crashes. The command refuses
such a value itself.

**What the proof tool shows:**

- `one_line`: take the name `tool` and each value of 0 to 32 bytes. An accepted line is the name, a
  colon, a space, exactly this value and one `\n`. The value is not empty, and it has no byte below
  32 and no byte 127 in it.
- `good_values`: the function accepts each value of 1 to 32 letters, digits, `.`, `-` and spaces,
  with a letter or a digit at both ends. A function that refuses everything would pass the other
  two.
- `two_lines`: take two lines, one after the other, with the names `a` and `b` and two values of 0
  to 8 bytes. When another pair of values gives the same text, it is the same pair. The names are
  short, so that 8 bytes have room for a false line, such as `x\nb: y`.

**Why that is enough.** The command writes the same six names in the same order each time. Each
value ends at the first `\n` after its name, because no value holds a `\n`. So there are always six
lines, and each value is on its own line. This step is an argument in words. The proof tool did not
check it, and it did not check the code that joins the lines.

**What the proof does not cover:** longer values, the other limits of a value, and the fingerprints.
The cases and random values test them.

**Run it**, on Linux or macOS with Kani 0.69.0:

```sh
cd days/05-an-item-of-evidence/proof
cargo kani
```

A proof that cannot fail says nothing. So the judge also plants mistakes in a copy of the function,
and the proof must fail for each one.
