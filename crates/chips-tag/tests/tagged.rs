//! A test with the tag runs as before.

use chips_tag::requirement;

#[test]
#[requirement("RQ-one-door")]
fn a_tagged_test_still_runs() {
    assert_eq!(1 + 1, 2);
}
