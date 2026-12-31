const A: &[u8] = br#"a\" fn /* "#; const B: &CStr = cr#"" // "#;
#[test]
#[requirement("RQ-one-door")]
fn opens() {}
