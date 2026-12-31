#[requirement("RQ-one-door")]
#[ignore = "slow"]
#[should_panic(expected = "fn")]
#[cfg(windows)]
#[test]
#[allow(dead_code)]
fn a() {}
