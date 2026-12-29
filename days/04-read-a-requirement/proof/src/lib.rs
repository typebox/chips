//! The proof of day 4. `PROOF.md` says what it means. The builder does not change this file.
#![cfg(kani)]

use chips_core::{HeaderLine, header_line, next_line};

/// The longest text that the proofs look at.
const MAX: usize = 32;

/// `RQ-`, and then words of lowercase letters and digits with one `-` between them.
fn is_an_id(id: &[u8]) -> bool {
    let mut good = id.len() > 3 && id[0] == b'R' && id[1] == b'Q' && id[2] == b'-';
    let mut i = 3;
    while i < id.len() {
        let wrong_hyphen = id[i] == b'-' && (id[i - 1] == b'-' || i + 1 == id.len());
        good &= matches!(id[i], b'a'..=b'z' | b'0'..=b'9' | b'-') && !wrong_hyphen;
        i += 1;
    }
    good
}

/// `value` is all of `line` after its first `name` bytes.
fn is_the_rest(value: &[u8], line: &[u8], name: usize) {
    assert!(
        value.len() + name == line.len(),
        "a part of the line is lost"
    );
    let i: usize = kani::any();
    kani::assume(i < value.len());
    assert!(value[i] == line[name + i], "the value is not in the line");
}

/// Any text gives its first line and the text after it. No byte is lost, and the text gets shorter.
#[kani::proof]
#[kani::unwind(34)]
fn lines() {
    let bytes: [u8; MAX] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= MAX);
    let text = &bytes[..len];
    let Some((line, rest)) = next_line(text) else {
        assert!(len == 0, "a text without a line");
        return;
    };
    assert!(len > 0 && rest.len() < len, "the text does not get shorter");
    let end = len - line.len() - rest.len();
    kani::cover!(end == 2 && !rest.is_empty(), "a line end of Windows");
    match end {
        0 => assert!(rest.is_empty(), "text without a line end between"),
        1 => assert!(text[line.len()] == b'\n', "one byte that is no line end"),
        2 => assert!(text[line.len()] == b'\r' && text[line.len() + 1] == b'\n'),
        _ => assert!(false, "bytes are lost"),
    }
    let i: usize = kani::any();
    if i < line.len() {
        assert!(line[i] == text[i] && line[i] != b'\n', "the line is wrong");
        assert!(
            end != 1 || i + 1 < line.len() || line[i] != b'\r',
            "a `\\r` stays"
        );
    }
    if i < rest.len() {
        assert!(rest[i] == text[line.len() + end + i], "the rest is wrong");
    }
}

/// Any line that starts with `id: ` is an id exactly when it has the form of an id.
#[kani::proof]
#[kani::unwind(34)]
fn ids() {
    let mut bytes: [u8; MAX] = kani::any();
    let len: usize = kani::any();
    kani::assume(4 <= len && len <= MAX);
    (bytes[0], bytes[1], bytes[2], bytes[3]) = (b'i', b'd', b':', b' ');
    let line = &bytes[..len];
    let good = is_an_id(&line[4..]);
    kani::cover!(good && len == MAX, "a long id");
    match header_line(line) {
        Some(HeaderLine::Id(id)) => {
            assert!(good, "a wrong id is accepted");
            is_the_rest(id, line, 4);
        }
        Some(HeaderLine::Title(_)) => assert!(false, "an id is a title"),
        None => assert!(!good, "a good id is refused"),
    }
}

/// Any line at all has an answer. What comes out is in the line, and it has no line end.
#[kani::proof]
#[kani::unwind(34)]
fn header_lines() {
    let bytes: [u8; MAX] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= MAX);
    let line = &bytes[..len];
    let (value, name) = match header_line(line) {
        Some(HeaderLine::Id(id)) => {
            assert!(line[0] == b'i' && line[1] == b'd' && line[2] == b':' && line[3] == b' ');
            (id, 4)
        }
        Some(HeaderLine::Title(title)) => {
            let name = b"title: ";
            let mut i = 0;
            while i < 7 {
                assert!(line[i] == name[i], "another name is accepted");
                i += 1;
            }
            (title, 7)
        }
        None => return,
    };
    kani::cover!(name == 7 && len == MAX, "a long title");
    assert!(!value.is_empty(), "an empty value is accepted");
    is_the_rest(value, line, name);
    let i: usize = kani::any();
    kani::assume(i < value.len());
    assert!(
        value[i] >= b' ' && value[i] != 0x7f,
        "a value with a control character"
    );
}
