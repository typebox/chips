//! Strict base64: the form that the signature file and the list of signers take.

/// Decodes base64 with padding. The text has no line end and no space. Padding comes only at the
/// end, and every unused bit is 0. Any other text, and an empty text, has no value.
pub(crate) fn decode(text: &[u8]) -> Option<Vec<u8>> {
    if text.is_empty() || !text.len().is_multiple_of(4) {
        return None;
    }
    let pad = text.iter().rev().take_while(|&&b| b == b'=').count();
    if pad > 2 {
        return None;
    }
    let body = &text[..text.len() - pad];
    let rest = body.len() % 4;
    if (rest, pad) != (0, 0) && (rest, pad) != (2, 2) && (rest, pad) != (3, 1) {
        return None;
    }
    let values = body
        .iter()
        .map(|&c| value(c))
        .collect::<Option<Vec<u8>>>()?;
    let last = values.last().copied().unwrap_or(0);
    if (rest == 2 && last & 0x0f != 0) || (rest == 3 && last & 0x03 != 0) {
        return None;
    }
    let mut out = Vec::with_capacity(values.len() / 4 * 3 + 2);
    for group in values.chunks(4) {
        let n = group
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, &v)| n | u32::from(v) << (18 - 6 * i));
        out.extend_from_slice(&n.to_be_bytes()[1..group.len()]);
    }
    Some(out)
}

/// The six bits of one base64 character.
fn value(c: u8) -> Option<u8> {
    match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}
