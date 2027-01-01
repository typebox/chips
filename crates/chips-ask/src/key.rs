//! The API key of `chips ask`. It comes from one environment variable. chips sends it in one header
//! and never prints it, so a message shows only that the key is wrong.

use std::ffi::OsStr;

/// The name of the environment variable that holds the API key.
pub const VARIABLE: &str = "ANTHROPIC_API_KEY";

/// The key, when the value of the variable is one or more characters from `!` to `~`. This is a
/// rule of chips. It is stricter than a header, which can also hold a space or a tab.
///
/// # Errors
///
/// A reason in words, when the variable is not there, is not UTF-8, is empty, or has another
/// character.
pub fn check(value: Option<&OsStr>) -> Result<&str, &'static str> {
    let Some(value) = value else {
        return Err("it is not set");
    };
    let Some(key) = value.to_str() else {
        return Err("it has a character that is not from ! to ~");
    };
    if key.is_empty() || !key.bytes().all(|b| matches!(b, b'!'..=b'~')) {
        return Err("it must have one character or more, each from ! to ~");
    }
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::check;
    use std::ffi::OsStr;

    #[test]
    fn a_key_is_the_characters_from_bang_to_tilde() {
        assert_eq!(check(Some(OsStr::new("sk-a!~"))), Ok("sk-a!~"));
        assert!(check(Some(OsStr::new(""))).is_err());
        assert!(check(Some(OsStr::new("a b"))).is_err());
        assert!(check(Some(OsStr::new("a\n"))).is_err());
        assert!(check(Some(OsStr::new("\u{7f}"))).is_err());
        assert!(check(Some(OsStr::new("é"))).is_err());
        assert!(check(None).is_err());
    }
}
