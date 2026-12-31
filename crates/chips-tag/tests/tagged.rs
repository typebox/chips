//! A tagged test keeps its body and its other attributes: it must panic with the expected message.

use chips_tag::requirement;

#[requirement("RQ-rust-tag-changes-nothing")]
#[test]
#[should_panic(expected = "the body of the test runs")]
fn a_tagged_test_keeps_its_body_and_its_attributes() {
    panic!("the body of the test runs");
}
