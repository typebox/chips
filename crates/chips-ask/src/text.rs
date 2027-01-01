//! What makes a reply complete. chips prints the text of a reply only when the service says that
//! the model came to its end, and the reply has exactly one text. Any other reply is refused, so
//! that a text cut in the middle is never shown as a whole one.

use serde_json::Value;

/// The text of a reply, when the reply is complete. The reason for a reply that is not complete is
/// a few words for the message of `chips reply`.
///
/// # Errors
///
/// A reason in words, for a reply that is not UTF-8, is not one JSON object, or does not have the
/// form of a complete text.
pub fn complete_text(reply: &[u8]) -> Result<String, &'static str> {
    let text = std::str::from_utf8(reply).map_err(|_| "the reply is not UTF-8")?;
    // serde_json refuses a byte order mark at the start, so a file with one is not JSON.
    let Value::Object(object) =
        serde_json::from_str::<Value>(text).map_err(|_| "the reply is not JSON")?
    else {
        return Err("the reply is not one JSON object");
    };
    if object.get("type").and_then(Value::as_str) != Some("message") {
        return Err("the type of the reply is not message");
    }
    if object.get("stop_reason").and_then(Value::as_str) != Some("end_turn") {
        return Err(
            "the stop_reason is not end_turn, so chips does not know that the text is complete",
        );
    }
    let Some(content) = object.get("content").and_then(Value::as_array) else {
        return Err("the content of the reply is not a list");
    };
    // Each other thing in the list does not count, also when it is no object.
    let mut texts = content
        .iter()
        .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"));
    let (Some(block), None) = (texts.next(), texts.next()) else {
        return Err("the content of the reply does not have exactly one text");
    };
    let Some(text) = block.get("text").and_then(Value::as_str) else {
        return Err("the text of the reply is not a string");
    };
    if text.is_empty() {
        return Err("the text of the reply is empty");
    }
    // A line end and a tab are part of a text. Each other control character is refused, because a
    // reader would show it as something else, or not show it at all.
    if text
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err("the text of the reply has a control character");
    }
    Ok(text.to_string())
}

#[cfg(test)]
mod tests {
    use super::complete_text;

    fn reply(content: &str) -> String {
        format!(r#"{{"type":"message","stop_reason":"end_turn","content":[{content}]}}"#)
    }

    #[test]
    fn one_text_among_other_blocks_is_complete() {
        let other = r#"{"type":"thinking","thinking":"","signature":"c2ln"}"#;
        let text = r#"{"type":"text","text":"a\tb\nc"}"#;
        let got = complete_text(reply(&format!("{other},7,{text}")).as_bytes());
        assert_eq!(got.as_deref(), Ok("a\tb\nc"));
    }

    #[test]
    fn a_text_that_is_not_complete_is_refused() {
        let text = r#"{"type":"text","text":"x"}"#;
        let refused = |r: String| complete_text(r.as_bytes()).unwrap_err();
        assert_eq!(
            refused(reply(&format!("{text},{text}"))),
            "the content of the reply does not have exactly one text"
        );
        assert_eq!(
            refused(reply(r#"{"type":"text","text":"a\u0085b"}"#)),
            "the text of the reply has a control character"
        );
        assert_eq!(
            refused(r#"{"type":"message","stop_reason":"max_tokens","content":[]}"#.into()),
            "the stop_reason is not end_turn, so chips does not know that the text is complete"
        );
        assert_eq!(
            refused(format!("\u{feff}{}", reply(text))),
            "the reply is not JSON"
        );
    }
}
