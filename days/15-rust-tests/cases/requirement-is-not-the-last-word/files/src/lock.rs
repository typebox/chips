#[test]
#[requirement::a("x")]
fn a() {}
#[test]
#[a(requirement("x"))]
#[a = "requirement"]
fn b() {}
fn requirement() { requirement("x"); }
