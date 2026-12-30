//! Compares a receipt with the files of today. The receipt is current only when its requirement,
//! its build and its signature all agree with today.

/// What a receipt says about a requirement and a build, or what the files of today say.
pub struct Points<'a> {
    /// The id of the requirement, such as `RQ-one-door`.
    pub id: &'a [u8],
    /// The SHA-256 of the requirement, as 64 lowercase hex digits.
    pub requirement_sha256: &'a [u8],
    /// The SHA-256 of the build, as 64 lowercase hex digits.
    pub build_sha256: &'a [u8],
}

/// Which of the three points agree.
#[derive(Debug, PartialEq, Eq)]
pub struct Agreement {
    /// The id and the fingerprint of the requirement are those in the receipt.
    pub requirement: bool,
    /// The fingerprint of the build is the one in the receipt.
    pub build: bool,
    /// A person in the list of signers signed the receipt for the purpose `chips-receipt`.
    pub signature: bool,
}

impl Agreement {
    /// Whether the receipt is current: all three agree.
    pub fn is_current(&self) -> bool {
        self.requirement && self.build && self.signature
    }
}

/// Compares a receipt with the files of today. `signature` is the answer about the signature.
pub fn agreement(receipt: &Points<'_>, today: &Points<'_>, signature: bool) -> Agreement {
    Agreement {
        requirement: receipt.id == today.id
            && receipt.requirement_sha256 == today.requirement_sha256,
        build: receipt.build_sha256 == today.build_sha256,
        signature,
    }
}
