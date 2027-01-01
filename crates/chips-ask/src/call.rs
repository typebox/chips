//! The one call of `chips ask`: one `POST` with the bytes of the request, and the whole reply. chips
//! sends it once, follows no redirect, and uses no proxy, so the key goes only to the address given.

use crate::{MAX_FILE, VERSION};
use std::time::Duration;

/// The time for the whole call: from the request until the last byte of the reply.
const TIMEOUT: Duration = Duration::from_secs(600);

/// What came back: the status, and each byte of the body. The body is the reply that is kept.
pub struct Reply {
    /// The number with which the service answered, such as 200.
    pub status: u16,
    /// The bytes of the body, as they came.
    pub body: Vec<u8>,
}

/// Sends `request` to `address` with the key, and reads the whole body.
///
/// A status that is not 200 is a reply too, so it is returned and not an error. A call gives no
/// reply when there is no connection, or when the body is cut and its length or its parts say how
/// long it is, or when it is more than 16 MiB. A body with neither a length nor parts ends when the
/// connection closes, so a connection that breaks there looks like the end of the reply. Then only
/// the check of the JSON can see that the text is cut, and `chips` refuses that text.
///
/// # Errors
///
/// The words of the library for a call that gave no complete reply.
pub fn send(address: &str, key: &str, request: &[u8]) -> Result<Reply, String> {
    let config = ureq::Agent::config_builder()
        // The status is read like any other, so a refusal of the service is kept in the record.
        .http_status_as_error(false)
        // A redirect is never followed: the address of the service is the one in the record.
        .max_redirects(0)
        // No proxy, even when the environment names one, so the key goes to the address only.
        .proxy(None)
        // chips asks for no compressed reply. This build of the library has no code to read one.
        .accept_encoding("identity")
        .timeout_global(Some(TIMEOUT))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let mut reply = agent
        .post(address)
        .header("content-type", "application/json")
        .header("anthropic-version", VERSION)
        .header("x-api-key", key)
        .send(request)
        .map_err(|e| e.to_string())?;
    let status = reply.status().as_u16();
    let body = reply
        .body_mut()
        .with_config()
        .limit(MAX_FILE as u64)
        .read_to_vec()
        .map_err(|e| e.to_string())?;
    Ok(Reply { status, body })
}
