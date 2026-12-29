//! The proof of day 2. `PROOF.md` says what it means. The builder does not change this file.
#![cfg(kani)]

use chips_core::list_line;

/// Two lines with any text after them. The same text means the same line.
fn one_text_is_one_line<const H: usize, const N: usize, const ROOM: usize>() {
    assert!(ROOM == H + N + 3);
    let (hash_a, hash_b): ([u8; H], [u8; H]) = (kani::any(), kani::any());
    let (name_a, name_b): ([u8; N], [u8; N]) = (kani::any(), kani::any());
    let (len_a, len_b): (usize, usize) = (kani::any(), kani::any());
    kani::assume(len_a <= N && len_b <= N);

    let (mut text_a, mut text_b) = ([0; ROOM], [0; ROOM]);
    let a = list_line(&hash_a, &name_a[..len_a], &mut text_a);
    let b = list_line(&hash_b, &name_b[..len_b], &mut text_b);
    let (Some(end_a), Some(end_b)) = (a, b) else {
        return;
    };
    // Only the bytes up to the returned length are the line. Any text can follow: the rest of the
    // list.
    let (rest_a, rest_b): ([u8; ROOM], [u8; ROOM]) = (kani::any(), kani::any());
    let mut i = 0;
    while i < ROOM {
        if i >= end_a {
            text_a[i] = rest_a[i];
        }
        if i >= end_b {
            text_b[i] = rest_b[i];
        }
        i += 1;
    }
    kani::assume(text_a == text_b);
    kani::cover!(len_a == N, "the longest name gets this far");

    assert!(end_a > 0, "a line is never empty");
    assert!(end_a == end_b && len_a == len_b, "one text, two lengths");
    assert!(hash_a == hash_b, "one text, two fingerprints");
    let i: usize = kani::any();
    kani::assume(i < len_a);
    assert!(name_a[i] == name_b[i], "one text, two names");
}

/// Names of up to 4 bytes, for quick work.
#[kani::proof]
#[kani::unwind(12)]
fn short() {
    one_text_is_one_line::<4, 4, 11>();
}

/// A real fingerprint, and names of up to 32 bytes.
#[kani::proof]
#[kani::unwind(101)]
fn full() {
    one_text_is_one_line::<64, 32, 99>();
}

/// The function refuses a name that is empty or has a `\n`, a `\r` or a `\` in it, and no other.
#[kani::proof]
#[kani::unwind(40)]
fn refused_names() {
    let (hash, name): ([u8; 4], [u8; 32]) = (kani::any(), kani::any());
    let len: usize = kani::any();
    kani::assume(len <= 32);
    let mut line = [0; 39];
    let accepted = list_line(&hash, &name[..len], &mut line).is_some();
    let mut good = len > 0;
    let mut i = 0;
    while i < len {
        good &= !matches!(name[i], b'\n' | b'\r' | b'\\');
        i += 1;
    }
    kani::cover!(accepted && len == 32, "a long name is accepted");
    assert!(accepted == good, "a name is refused only for these reasons");
}
