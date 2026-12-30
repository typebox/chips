//! The proof of day 5. `PROOF.md` says what it means. The builder does not change this file.
#![cfg(kani)]

use chips_core::evidence_line;

/// The name of a real line.
const TOOL: &[u8] = b"tool";

/// The names of two lines that follow each other. They are short, so that a value of 8 bytes has
/// room for a false second line, such as `x\nb: y`.
const FIRST: &[u8] = b"a";
const SECOND: &[u8] = b"b";

/// Any value of up to `N` bytes.
fn any_value<const N: usize>(bytes: &[u8; N]) -> &[u8] {
    let len: usize = kani::any();
    kani::assume(len <= N);
    &bytes[..len]
}

/// The two values are the same.
fn assert_same(a: &[u8], b: &[u8]) {
    assert!(a.len() == b.len(), "one text has two values");
    let i: usize = kani::any();
    kani::assume(i < a.len());
    assert!(a[i] == b[i], "one text has two values");
}

/// A line is the name, a colon, a space, the value and one line end. No other line end is in it.
#[kani::proof]
#[kani::unwind(35)]
fn one_line() {
    let bytes: [u8; 32] = kani::any();
    let value = any_value(&bytes);
    let mut line = [0; 39];
    let Some(len) = evidence_line(TOOL, value, &mut line) else {
        return;
    };
    kani::cover!(value.len() == 32, "a long value is accepted");
    assert!(!value.is_empty(), "an empty value is accepted");
    assert!(len == value.len() + 7, "the line has another length");
    assert!(line[0] == b't' && line[1] == b'o' && line[2] == b'o' && line[3] == b'l');
    assert!(line[4] == b':' && line[5] == b' ' && line[len - 1] == b'\n');
    let i: usize = kani::any();
    kani::assume(i < value.len());
    assert!(line[6 + i] == value[i], "the value is not in the line");
    assert!(
        value[i] >= b' ' && value[i] != 0x7f,
        "a control character is in the line"
    );
}

/// A value of only letters, digits, `.`, `-` and spaces is good, when a letter or a digit is at
/// both ends. A function that refuses too much would pass the other proofs.
#[kani::proof]
#[kani::unwind(35)]
fn good_values() {
    let bytes: [u8; 32] = kani::any();
    let value = any_value(&bytes);
    kani::assume(!value.is_empty());
    let mut i = 0;
    while i < value.len() {
        let inside = i > 0 && i + 1 < value.len();
        kani::assume(
            value[i].is_ascii_alphanumeric() || (inside && matches!(value[i], b'.' | b'-' | b' ')),
        );
        i += 1;
    }
    let mut line = [0; 39];
    let accepted = evidence_line(TOOL, value, &mut line).is_some();
    assert!(accepted, "a good value is refused");
}

/// Two pairs of values that give the same two lines are the same pair. So no tool name can change
/// the version, and no version can change what comes before it.
#[kani::proof]
#[kani::unwind(26)]
fn two_lines() {
    let (a, b, c, d): ([u8; 8], [u8; 8], [u8; 8], [u8; 8]) =
        (kani::any(), kani::any(), kani::any(), kani::any());
    let (tool, version) = (any_value(&a), any_value(&b));
    let (other_tool, other_version) = (any_value(&c), any_value(&d));
    let (mut one, mut two) = ([0; 24], [0; 24]);
    let Some(n) = evidence_line(FIRST, tool, &mut one) else {
        return;
    };
    let Some(m) = evidence_line(SECOND, version, &mut one[n..]) else {
        return;
    };
    let Some(p) = evidence_line(FIRST, other_tool, &mut two) else {
        return;
    };
    let Some(q) = evidence_line(SECOND, other_version, &mut two[p..]) else {
        return;
    };
    kani::assume(n + m == p + q);
    let mut i = 0;
    while i < 24 {
        kani::assume(i >= n + m || one[i] == two[i]);
        i += 1;
    }
    kani::cover!(tool.len() == 8 && version.len() == 8, "two long values");
    assert_same(tool, other_tool);
    assert_same(version, other_version);
}
