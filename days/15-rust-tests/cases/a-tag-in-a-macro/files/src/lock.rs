proptest! {
    #[test]
    #[requirement("RQ-one-door")]
    fn opens(a in 0..9) {}
}
macro_rules! m { ($n:ident) => { #[test] #[requirement("RQ-back-door")] fn $n() {} } }
