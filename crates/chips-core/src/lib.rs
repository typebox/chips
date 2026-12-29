//! The core of chips.
//!
//! The core hashes, checks a signature, reads a requirement, and ties an item of evidence to a
//! build. It is small enough to read each line once. It prints nothing, reads no command line,
//! starts no AI and knows no plugin.
//!
//! Day 1 adds the hash, [`sha256_hex`]. `docs/plan.md` has the order.

use sha2::{Digest, Sha256};
use std::io::{self, Read};

/// Reads every byte of `reader` and returns its SHA-256 fingerprint: 64 lowercase hex digits.
///
/// The bytes are taken as they are. Nothing is tidied, so a file with Windows line ends and the
/// same text with Unix line ends have different fingerprints.
///
/// # Errors
///
/// The first read error of `reader`. Then there is no fingerprint.
pub fn sha256_hex(mut reader: impl Read) -> io::Result<String> {
    let mut hasher = Sha256::new();
    let mut buf = [0; 64 * 1024];
    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => hasher.update(&buf[..n]),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_million_a_takes_many_reads_and_keeps_the_published_answer() {
        let million = vec![b'a'; 1_000_000];
        assert_eq!(
            sha256_hex(&million[..]).unwrap(),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn a_read_error_is_the_error_and_there_is_no_fingerprint() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("disk gone"))
            }
        }
        let err = sha256_hex(Broken).unwrap_err();
        assert_eq!(err.to_string(), "disk gone");
    }
}
