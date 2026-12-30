//! The proof of day 6. `PROOF.md` says what it means. The builder does not change this file.
#![cfg(kani)]

use chips_core::{evidence_line, evidence_value};

/// The name of a line. It is short, so that a text of 24 bytes has room for more than one line.
const NAME: &[u8] = b"ab";

/// The first bytes of `bytes`, up to all of them.
fn any_part<const N: usize>(bytes: &[u8; N]) -> &[u8] {
    let len: usize = kani::any();
    kani::assume(len <= N);
    &bytes[..len]
}

/// The two texts are the same.
fn assert_same(a: &[u8], b: &[u8]) {
    assert!(a.len() == b.len(), "the two have another length");
    let i: usize = kani::any();
    if i < a.len() {
        assert!(a[i] == b[i], "a byte is not the same");
    }
}

/// When the reader accepts a line of any text, writing the line again gives the same bytes, and the
/// rest is all that comes after them.
#[kani::proof]
#[kani::unwind(27)]
fn read_then_write() {
    let bytes: [u8; 24] = kani::any();
    let text = any_part(&bytes);
    let Some((value, rest)) = evidence_value(NAME, text) else {
        return;
    };
    kani::cover!(value.len() == 19, "a long value");
    kani::cover!(value.len() == 1 && rest.len() == 18, "a long rest");
    let mut line = [0; 27];
    let Some(len) = evidence_line(NAME, value, &mut line) else {
        panic!("the reader accepts a value that the writer refuses");
    };
    assert!(len <= text.len(), "the reader accepts a line with no end");
    assert_same(&line[..len], &text[..len]);
    assert_same(rest, &text[len..]);
}

/// The reader finds each value that the writer wrote, with any text after the line.
#[kani::proof]
#[kani::unwind(29)]
fn write_then_read() {
    let (a, b): ([u8; 16], [u8; 6]) = (kani::any(), kani::any());
    let (value, after) = (any_part(&a), any_part(&b));
    let mut text = [0; 27];
    let Some(len) = evidence_line(NAME, value, &mut text) else {
        return;
    };
    let mut i = 0;
    while i < after.len() {
        text[len + i] = after[i];
        i += 1;
    }
    kani::cover!(value.len() == 16 && after.len() == 6, "a long value");
    let Some((found, rest)) = evidence_value(NAME, &text[..len + after.len()]) else {
        panic!("the reader refuses a line that the writer wrote");
    };
    assert_same(found, value);
    assert_same(rest, after);
}
