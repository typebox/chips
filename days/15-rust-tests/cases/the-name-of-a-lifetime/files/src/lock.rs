fn a<'a, 'b>(x: &'a str, y: &'b str) -> &'a str { 'x: loop { break 'x; } x }
const Q: &'static str = "'";
#[test]
#[requirement("RQ-one-door")]
fn opens() {}
