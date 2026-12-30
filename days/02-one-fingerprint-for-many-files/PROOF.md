# The proof of day 2

**What must be true:** two different lists of files never give the same text. If they could, one
fingerprint would stand for two sets of files.

**What the proof tool shows.** Take two lines, for any two files. Each line is as long as the
function says. Put any text after each one. If the two full texts are the same, then the two lines
are the same: the same fingerprint, the same name and the same length.

**Why that is enough.** When two lists give the same text, their first lines are the same. Take that
line away from both. The two texts that remain are the same again, so their next lines are the same.
Continue until both texts are empty. No line is empty, so both lists end at the same time. This step
is an argument in words. The proof tool did not check it.

**What it needs from the build.** `chips-core` must have this function, and the command makes each
line of the list with it:

```rust
/// Writes one line of the list at the start of `line`, and returns its length in bytes.
///
/// It returns `None` for a name that is empty or has a `\n`, a `\r` or a `\` in it. The caller
/// gives a `line` with at least `fingerprint.len() + name.len() + 3` bytes.
pub fn list_line(fingerprint: &[u8], name: &[u8], line: &mut [u8]) -> Option<usize>
```

Write it with plain loops, one byte at a time. The proof tool cannot follow a `Vec` that grows, a
chain of iterators or `contains` in a useful time.

**A second proof** says which names `list_line` refuses. It refuses an empty name and a name with a
`\n`, a `\r` or a `\` in it, and no other name. So `list_line` accepts bytes that are not UTF-8. The
command refuses such a name itself, and also a name that is there two times.

**How large.** The fingerprint has 64 bytes in the full proof. The two quick proofs use 4, so
`list_line` must take a fingerprint of any length. The name has 0 to 32 bytes, each of any value.
The proof does not cover a longer name, but that name must work. The proofs do not cover the form of
a line, such as the two spaces, the order of the lines, or reading the files. The cases do.

**Run it**, on Linux or macOS with Kani 0.69.0:

```sh
cd days/02-one-fingerprint-for-many-files/proof
cargo kani --harness short          # names of up to 4 bytes, for quick work
cargo kani                          # all of it
```

A proof that cannot fail says nothing. So the judge also plants mistakes in a copy of the function,
and the proof must fail for each one.
