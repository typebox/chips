const A: &str = r#"
#[test]
#[requirement("RQ-back-door")]
fn back() {}
"#;
#[test]
#[requirement("RQ-one-door")]
fn opens() {}
