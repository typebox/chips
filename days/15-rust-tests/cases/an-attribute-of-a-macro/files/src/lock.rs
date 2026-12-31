macro_rules! door {
    ($(#[$m:meta])* $name:ident) => {
        $(#[$m])*
        #[test]
        #[requirement("RQ-one-door")]
        fn $name() {}
    };
}
