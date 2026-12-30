# The proof of day 8

**What must be true:** chips says yes only when the requirement, the build and the signature all
agree. When all three agree, it says yes.

**What it needs from the build.** `chips-core` must have these three items, and the command gets its
answer from them:

```rust
/// What a receipt says about a requirement and a build, or what the files of today say.
pub struct Points<'a> {
    pub id: &'a [u8],
    pub requirement_sha256: &'a [u8],
    pub build_sha256: &'a [u8],
}

/// Which of the three points agree.
pub struct Agreement {
    pub requirement: bool,
    pub build: bool,
    pub signature: bool,
}

impl Agreement {
    /// Whether the receipt is current: all three agree.
    pub fn is_current(&self) -> bool
}

/// Compares a receipt with the files of today. `signature` is the answer about the signature.
pub fn agreement(receipt: &Points, today: &Points, signature: bool) -> Agreement
```

A comparison of two slices with `==` is fine here. Write a doc comment on each public field too.

**What the proof tool shows.** Each side has an id of 0 to 8 bytes and two fingerprints of 64 bytes.
The answer about the signature is yes or no.

- `yes_means_all_agree`: when `is_current` is true, the signature is good and the two sides have the
  same id and the same two fingerprints.
- `each_point_speaks_for_itself`: a point that agrees is `true`, and no other point changes that. A
  point that does not agree is never `true`.
- `all_agree_means_yes`: when all three agree, `is_current` is true.

**Why that is enough.** The command gives `agreement` what it read, and says yes only when
`is_current` is true. That last step is an argument in words: the judge reads the command to see
that it is so.

**What the proof does not cover:** a longer id, the reading of the files, the fingerprints and the
signature. The proof takes the answer about the signature as given, because the mathematics in it is
too much for the proof tool. The cases, `sha256sum` and `ssh-keygen` test these parts.

**Run it**, on Linux or macOS with Kani 0.69.0:

```sh
cd days/08-is-it-still-true/proof
cargo kani
```

A proof that cannot fail says nothing. So the judge also plants mistakes in a copy of the function,
and the proof must fail for each one that shows within these sizes. A case catches a mistake in a
longer id.
