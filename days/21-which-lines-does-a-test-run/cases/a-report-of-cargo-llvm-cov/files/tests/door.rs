#[test]
#[requirement("RQ-one-door")]
fn a_guest_with_the_key_comes_in() {
    assert!(house::door::open("blue"));
}
