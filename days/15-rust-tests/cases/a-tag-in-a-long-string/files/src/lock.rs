const A: &str = "
#[test]
#[requirement(\"RQ-back-door\")]
fn a() {}
";
#[test]
#[requirement("RQ-one-door")]
fn opens() {}
