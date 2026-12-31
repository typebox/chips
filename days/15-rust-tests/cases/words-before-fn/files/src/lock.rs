#[test]
#[requirement("RQ-one-door")]
pub fn a() {}
#[test]
#[requirement("RQ-one-door")]
pub(crate) fn a() {}
#[test]
#[requirement("RQ-one-door")]
pub(in crate::a) fn a() {}
#[test]
#[requirement("RQ-one-door")]
async fn a() {}
#[test]
#[requirement("RQ-one-door")]
const fn a() {}
#[test]
#[requirement("RQ-one-door")]
unsafe fn a() {}
#[test]
#[requirement("RQ-one-door")]
safe fn a() {}
#[test]
#[requirement("RQ-one-door")]
extern fn a() {}
#[test]
#[requirement("RQ-one-door")]
extern "C" fn a() {}
#[test]
#[requirement("RQ-one-door")]
extern r"C" fn a() {}
#[test]
#[requirement("RQ-one-door")]
pub(super) const async unsafe extern "C" fn a() {}
