#[test]
#[cfg_attr(windows, requirement("x"))]
#[a(#[requirement("RQ-one-door")])]
fn a() {}
