#[tokio::test(flavor = "multi_thread")]
#[requirement("RQ-one-door")]
async fn a() {}
#[rstest]
#[requirement("RQ-one-door")]
fn b() {}
#[::a::b::wasm_bindgen_test]
#[requirement("RQ-one-door")]
fn c() {}
