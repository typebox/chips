//! The request of one audit, as bytes. It is one JSON object on one line, with the keys in a fixed
//! order, so that the same files always give the same bytes. The audit compares these bytes with
//! `request.json` of a record, so nothing in this form may depend on the machine.

use crate::question::QUESTION;
use serde_json::Value;

/// Whether `text` is a model: one or more ASCII letters, digits, or one of `.`, `-`, `_`, `:`, `/`
/// and `@`. The model goes into the request as it is, so no other character can be in it.
pub fn is_model(text: &str) -> bool {
    !text.is_empty()
        && text.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b':' | b'/' | b'@')
        })
}

/// The model that a `request.json` names, when its bytes are one JSON object in UTF-8 and its
/// `model` is a string of the form of a model. Otherwise there is none, and the record is old.
pub fn model_of(bytes: &[u8]) -> Option<String> {
    match serde_json::from_slice::<Value>(bytes) {
        Ok(Value::Object(object)) => object
            .get("model")?
            .as_str()
            .filter(|model| is_model(model))
            .map(str::to_string),
        _ => None,
    }
}

/// The bytes of the request for `model`, with one text for each file, in the order that the caller
/// gives them. The line end after the object is the last byte.
pub fn request_bytes(model: &str, texts: &[String]) -> Vec<u8> {
    let parts: Vec<String> = texts
        .iter()
        .map(|text| format!("{{\"type\":\"text\",\"text\":{}}}", quoted(text)))
        .collect();
    let model = quoted(model);
    let system = quoted(QUESTION);
    let content = parts.join(",");
    format!(
        "{{\"model\":{model},\"max_tokens\":16000,\"system\":{system},\"messages\":[{{\"role\":\"user\",\"content\":[{content}]}}]}}\n"
    )
    .into_bytes()
}

/// A string as JSON. serde_json writes the escapes that the request has: `\"`, `\\`, the short forms
/// of the control characters, and `\u00` with two hex digits for the others.
fn quoted(text: &str) -> String {
    Value::String(text.to_string()).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_has_only_the_clear_characters() {
        for clear in ["claude-opus-5-6", "a.b_c:d/e@f", "0"] {
            assert!(is_model(clear), "{clear}");
        }
        for wrong in ["", " ", "a b", "a\nb", "a\"b", "a\\b", "é", "a+b"] {
            assert!(!is_model(wrong), "{wrong:?}");
        }
    }

    #[test]
    fn the_model_of_a_request_is_read_only_from_a_clear_object() {
        assert_eq!(
            model_of(br#"{"model":"m-1","messages":[]}"#).as_deref(),
            Some("m-1")
        );
        for wrong in [
            &br#"[{"model":"m"}]"#[..],
            br#"{"model":1}"#,
            br#"{"model":"a b"}"#,
            br#"{"messages":[]}"#,
            b"\xef\xbb\xbf{\"model\":\"m\"}",
            b"{\"model\":\"\xff\"}",
            b"",
        ] {
            assert_eq!(model_of(wrong), None, "{wrong:?}");
        }
    }

    #[test]
    fn a_request_has_its_keys_in_order_and_one_line_end() {
        let bytes = request_bytes("m", &["a\"b\\c\u{1f}\td".to_string()]);
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.starts_with(r#"{"model":"m","max_tokens":16000,"system":"You compare "#));
        let last = r#"{"type":"text","text":"a\"b\\c\u001f\td"}]}]}"#;
        assert!(text.ends_with(&format!("{last}\n")), "{text}");
        assert_eq!(text.matches('\n').count(), 1);
    }
}
