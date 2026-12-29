//! The parts of the SSH format that the signature file and the list of signers share.

/// Splits a text into lines. A line ends with `\n` or with `\r\n`, and the last line can have no
/// line end. Any other `\r` has no value, and so has the whole text.
pub(crate) fn lines(text: &[u8]) -> Option<Vec<&[u8]>> {
    let mut parts: Vec<&[u8]> = text.split(|&b| b == b'\n').collect();
    let last = parts.pop()?;
    let mut out = Vec::with_capacity(parts.len() + 1);
    for line in parts {
        out.push(strip_cr(line)?);
    }
    if !last.is_empty() {
        if last.contains(&b'\r') {
            return None;
        }
        out.push(last);
    }
    Some(out)
}

/// The line without its `\r` at the end. A `\r` anywhere else has no value.
fn strip_cr(line: &[u8]) -> Option<&[u8]> {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    (!line.contains(&b'\r')).then_some(line)
}

/// Reads the parts of an SSH text. A text is its length in four bytes, the largest first, and then
/// so many bytes.
pub(crate) struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    /// A reader at the start of `bytes`.
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self(bytes)
    }

    /// The next `n` bytes, or no value when fewer are left.
    pub(crate) fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.0.len() < n {
            return None;
        }
        let (head, tail) = self.0.split_at(n);
        self.0 = tail;
        Some(head)
    }

    /// The next text, without its length.
    pub(crate) fn text(&mut self) -> Option<&'a [u8]> {
        let len = u32::from_be_bytes(self.take(4)?.try_into().ok()?);
        self.take(usize::try_from(len).ok()?)
    }

    /// Whether every byte is read.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The 32 bytes of the key in a public key blob of type `ssh-ed25519`.
pub(crate) fn ed25519_key(blob: &[u8]) -> Option<[u8; 32]> {
    let mut r = Reader::new(blob);
    if r.text()? != b"ssh-ed25519" {
        return None;
    }
    let key = r.text()?;
    if !r.is_empty() {
        return None;
    }
    key.try_into().ok()
}

/// The 64 bytes of a signature blob of type `ssh-ed25519`.
pub(crate) fn ed25519_signature(blob: &[u8]) -> Option<[u8; 64]> {
    let mut r = Reader::new(blob);
    if r.text()? != b"ssh-ed25519" {
        return None;
    }
    let signature = r.text()?;
    if !r.is_empty() {
        return None;
    }
    signature.try_into().ok()
}
