//! The address that `chips ask` calls, and that a record keeps. It has one of two forms, and each
//! other text is refused, so that no library can read it as another address.

/// Whether `text` is an address that chips calls: `https://<computer>[:<port>]/<path>`, or
/// `http://127.0.0.1[:<port>]/<path>`, which is this computer.
pub fn is_address(text: &str) -> bool {
    let (secure, rest) = if let Some(rest) = text.strip_prefix("https://") {
        (true, rest)
    } else if let Some(rest) = text.strip_prefix("http://") {
        (false, rest)
    } else {
        return false;
    };
    // The path starts at the first `/`, so a `:` after it is never a port.
    let Some(at) = rest.find('/') else {
        return false;
    };
    let (authority, path) = (&rest[..at], &rest[at + 1..]);
    let (computer, port) = match authority.split_once(':') {
        Some((computer, port)) => (computer, Some(port)),
        None => (authority, None),
    };
    // Plain `http` goes only to this computer, so the text of a key never leaves it.
    let computer_is_clear = if secure {
        is_computer(computer)
    } else {
        computer == "127.0.0.1"
    };
    computer_is_clear && port.is_none_or(is_port) && is_path(path)
}

/// One or more ASCII letters, digits, `.` and `-`.
fn is_computer(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
}

/// A number from 1 to 65535, with no 0 before it. `0443` is refused, and so is `0`.
fn is_port(text: &str) -> bool {
    !text.is_empty()
        && !text.starts_with('0')
        && text.bytes().all(|b| b.is_ascii_digit())
        && text.parse::<u16>().is_ok()
}

/// The path after the first `/`. It may be empty, and it has only these characters: ASCII letters
/// and digits, `/`, `.`, `-`, `_`, `~` and `:`. No part between two `/`, or after the last one, is
/// `.` or `..`, because some libraries change such a path.
fn is_path(text: &str) -> bool {
    text.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'-' | b'_' | b'~' | b':'))
        && text.split('/').all(|part| part != "." && part != "..")
}

#[cfg(test)]
mod tests {
    use super::is_address;

    #[test]
    fn the_two_forms_are_clear_and_the_rest_is_not() {
        for clear in [
            "https://api.anthropic.com/v1/messages",
            "https://example.com:8443/",
            "https://a-b.c:1/",
            "http://127.0.0.1/v1",
            "http://127.0.0.1:65535/v1/messages",
            "https://h/~a_b:c/d-e.f",
            "https://h//x",
        ] {
            assert!(is_address(clear), "{clear}");
        }
        for wrong in [
            "",
            "https://",
            "https://h",
            "https://h:/v1",
            "https://h:0/v1",
            "https://h:0443/v1",
            "https://h:65536/v1",
            "https://h:1+/v1",
            "https://user@h/v1",
            "https://h/v1?x=1",
            "https://h/v1#x",
            "https://h/%41",
            "https://h/v1/.",
            "https://h/./v1",
            "https://h/../v1",
            "https://h/v1/..",
            "https://h/a=b",
            "https://h/a@b",
            "HTTPS://h/v1",
            "ftp://h/v1",
            "http://localhost/v1",
            "http://127.0.0.2/v1",
            "http://example.com/v1",
            "https://h_x/v1",
            "https://h:1:2/v1",
        ] {
            assert!(!is_address(wrong), "{wrong}");
        }
    }
}
