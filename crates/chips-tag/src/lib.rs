//! The attribute `requirement` for a test in Rust. chips reads the tag in the code, and this crate
//! only lets Rust accept it. No crate of the build of chips depends on it.

use proc_macro::TokenStream;

/// The tag of a test, such as `#[requirement("RQ-one-door")]`. It changes nothing: the function
/// after it is given back as it was.
#[proc_macro_attribute]
pub fn requirement(_args: TokenStream, item: TokenStream) -> TokenStream {
    item
}
