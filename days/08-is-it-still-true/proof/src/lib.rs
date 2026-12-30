//! The proof of day 8. `PROOF.md` says what it means. The builder does not change this file.
#![cfg(kani)]

use chips_core::{Points, agreement};

/// The longest id in the proof. A fingerprint has its full 64 characters.
const ID: usize = 8;

/// The bytes that one side of the comparison has.
#[derive(Clone, Copy)]
struct Side {
    id: [u8; ID],
    len: usize,
    requirement: [u8; 64],
    build: [u8; 64],
}

impl Side {
    fn any() -> Side {
        let len: usize = kani::any();
        kani::assume(len <= ID);
        Side {
            id: kani::any(),
            len,
            requirement: kani::any(),
            build: kani::any(),
        }
    }

    fn id(&self) -> &[u8] {
        &self.id[..self.len]
    }

    fn points(&self) -> Points<'_> {
        Points {
            id: self.id(),
            requirement_sha256: &self.requirement,
            build_sha256: &self.build,
        }
    }
}

/// The two texts are the same.
fn assert_same(a: &[u8], b: &[u8]) {
    assert!(a.len() == b.len(), "the two have another length");
    let i: usize = kani::any();
    if i < a.len() {
        assert!(a[i] == b[i], "a byte is not the same");
    }
}

/// A yes means that all three agree.
#[kani::proof]
#[kani::unwind(66)]
fn yes_means_all_agree() {
    let (receipt, today, signature) = (Side::any(), Side::any(), kani::any());
    if agreement(&receipt.points(), &today.points(), signature).is_current() {
        kani::cover!(receipt.len == ID, "a yes with a long id");
        assert!(signature, "a yes with no good signature");
        assert_same(receipt.id(), today.id());
        assert_same(&receipt.requirement, &today.requirement);
        assert_same(&receipt.build, &today.build);
    }
}

/// When a point agrees, chips says so, and no other point changes that. When it does not agree,
/// chips never says that it does.
#[kani::proof]
#[kani::unwind(66)]
fn each_point_speaks_for_itself() {
    let (receipt, today, signature) = (Side::any(), Side::any(), kani::any());
    let found = agreement(&receipt.points(), &today.points(), signature);
    assert!(
        found.signature == signature,
        "the answer about the signature changed"
    );
    if found.requirement {
        assert_same(receipt.id(), today.id());
        assert_same(&receipt.requirement, &today.requirement);
    }
    if found.build {
        assert_same(&receipt.build, &today.build);
    }
    kani::cover!(
        found.requirement && !found.build && !found.signature,
        "only the requirement"
    );
    kani::cover!(
        !found.requirement && found.build && found.signature,
        "all but the requirement"
    );

    // The same requirement with any build, and the same build with any requirement.
    let same_requirement = Side {
        build: today.build,
        ..receipt
    };
    let found = agreement(&receipt.points(), &same_requirement.points(), signature);
    assert!(found.requirement, "the requirement is the same");
    let same_build = Side {
        build: receipt.build,
        ..today
    };
    let found = agreement(&receipt.points(), &same_build.points(), signature);
    assert!(found.build, "the build is the same");
}

/// When all three agree, the answer is yes.
#[kani::proof]
#[kani::unwind(66)]
fn all_agree_means_yes() {
    let receipt = Side::any();
    let today = receipt;
    kani::cover!(receipt.len == ID, "a long id");
    assert!(
        agreement(&receipt.points(), &today.points(), true).is_current(),
        "all three agree, and the answer is no"
    );
}
