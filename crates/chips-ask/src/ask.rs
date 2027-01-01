//! The command `chips ask <address> <request> <record>`. Before the call there are only the folder
//! and `request.json`. After the call it writes `reply.json` and then `record.txt`, and then it
//! checks the record as `chips reply` does, so the text that it prints is the text that a later
//! `chips reply` prints.

use crate::address::is_address;
use crate::call::send;
use crate::key;
use crate::record::record_text;
use crate::reply::{check, read_file};
use chips_core::sha256_hex;
use chips_plugin::{Exit, report};
use serde_json::Value;
use std::ffi::{OsStr, OsString};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// Runs the command with the arguments after its name. `key` is the value of the environment
/// variable, which the caller reads, so that a test can give another one.
///
/// # Errors
///
/// The error of writing to `out` or `err`, or of a file that cannot be checked, as `chips` shows it.
pub fn run(
    args: &[OsString],
    key: Option<&OsStr>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    let [address, request, record] = args else {
        writeln!(err, "chips: usage: {}", crate::ASK_USAGE)?;
        return Ok(Exit::Usage);
    };
    // The address comes first, so a wrong one never reads a file or uses the key.
    let Some(address) = address.to_str().filter(|text| is_address(text)) else {
        let reason =
            "it is not https://<computer>[:<port>]/<path>, nor http://127.0.0.1[:<port>]/<path>";
        writeln!(err, "address: {reason}")?;
        return Ok(Exit::Usage);
    };
    let secret = match key::check(key) {
        Ok(secret) => secret,
        Err(reason) => {
            writeln!(err, "{}: {reason}", key::VARIABLE)?;
            return Ok(Exit::Error);
        }
    };
    let body = match read_request(request) {
        Ok(body) => body,
        Err(line) => return report(err, &[line]),
    };
    let shown = record.to_string_lossy().into_owned();
    let dir = Path::new(record);
    // A folder that is already there is refused, so a record is never written over.
    if let Err(e) = fs::create_dir(dir) {
        return report(err, &[format!("{shown}: {e}")]);
    }
    let request_sha256 = sha256_hex(&body[..])?;
    if let Err(e) = write_new(&dir.join("request.json"), &body) {
        return report(err, &[format!("{shown}/request.json: {e}")]);
    }
    let call = match send(address, secret, &body) {
        Ok(call) => call,
        Err(reason) => return report(err, &[format!("{address}: {reason}")]),
    };
    let reply_sha256 = sha256_hex(&call.body[..])?;
    if let Err(e) = write_new(&dir.join("reply.json"), &call.body) {
        return report(err, &[format!("{shown}/reply.json: {e}")]);
    }
    let text = record_text(address, &request_sha256, call.status, &reply_sha256);
    if let Err(e) = write_new(&dir.join("record.txt"), text.as_bytes()) {
        return report(err, &[format!("{shown}/record.txt: {e}")]);
    }
    check(record.as_os_str(), out, err)
}

/// The bytes of the request, when they are one JSON object in UTF-8. They are sent as they are.
fn read_request(path: &OsStr) -> Result<Vec<u8>, String> {
    let shown = path.to_string_lossy().into_owned();
    let bytes = read_file(Path::new(path), &shown)?;
    let is_object = std::str::from_utf8(&bytes)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .is_some_and(|value| value.is_object());
    if !is_object {
        return Err(format!("{shown}: it is not one JSON object in UTF-8"));
    }
    Ok(bytes)
}

/// Writes a new file and waits until its bytes are on the disk, so that a record which chips has
/// written before a call is there when the call starts.
fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::run;
    use chips_plugin::Exit;
    use std::ffi::{OsStr, OsString};
    use std::fs;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::path::{Path, PathBuf};
    use std::thread;
    use std::time::{Duration, Instant};

    const HEAD: &[u8] =
        br#"{"type":"message","stop_reason":"end_turn","content":[{"type":"text","text":""#;
    const TAIL: &[u8] = br#""}]}"#;

    /// How long a false server waits for its call. chips makes the call at once, so only a bug
    /// waits this long, and then the test fails instead of hanging.
    const WAIT: Duration = Duration::from_secs(20);

    /// A reply of exactly `len` bytes, with one text of the rest.
    fn reply_of(len: usize) -> Vec<u8> {
        let mut body = HEAD.to_vec();
        body.resize(len - TAIL.len(), b'a');
        body.extend_from_slice(TAIL);
        body
    }

    /// One connection, or none when no call came within `WAIT`.
    fn accept_within(listener: &TcpListener) -> Option<TcpStream> {
        listener.set_nonblocking(true).unwrap();
        let until = Instant::now() + WAIT;
        loop {
            match listener.accept() {
                Ok((stream, _)) => {
                    // An accepted socket can keep the non-blocking mode of the listener.
                    stream.set_nonblocking(false).unwrap();
                    return Some(stream);
                }
                Err(_) if Instant::now() < until => thread::sleep(Duration::from_millis(5)),
                Err(_) => return None,
            }
        }
    }

    /// A false server for one call. With `Some(body)` it reads the call and gives back `body` with
    /// the status 200. With `None` it closes the connection at once, after the call came. It returns
    /// the address, and the thread that serves the one call.
    fn serve(reply: Option<Vec<u8>>) -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/v1/messages", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let Some(mut stream) = accept_within(&listener) else {
                return;
            };
            let Some(body) = reply else {
                return;
            };
            let mut got = Vec::new();
            let mut part = [0; 8192];
            loop {
                let n = stream.read(&mut part).unwrap_or(0);
                got.extend_from_slice(&part[..n]);
                let Some(head) = got.windows(4).position(|w| w == b"\r\n\r\n") else {
                    if n == 0 {
                        return;
                    }
                    continue;
                };
                let text = String::from_utf8_lossy(&got[..head]).to_lowercase();
                let length = text
                    .lines()
                    .find_map(|line| line.strip_prefix("content-length:"))
                    .map_or(0, |n| n.trim().parse::<usize>().unwrap());
                if got.len() >= head + 4 + length || n == 0 {
                    break;
                }
            }
            // The client may stop reading a reply that is too large, so a write error is not ours.
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
        });
        (address, handle)
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("chips-ask-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("request.json"), br#"{"model":"m","messages":[]}"#).unwrap();
        dir
    }

    fn words(items: &[&str]) -> Vec<OsString> {
        items.iter().map(OsString::from).collect()
    }

    /// Runs `chips ask` against `address`, with the request of `dir`, and the record `dir/record`.
    fn ask(dir: &Path, address: &str, key: Option<&OsStr>) -> (Exit, Vec<u8>, Vec<u8>) {
        let args = words(&[
            "ask",
            address,
            &dir.join("request.json").to_string_lossy(),
            &dir.join("record").to_string_lossy(),
        ]);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = run(&args[1..], key, &mut out, &mut err).unwrap();
        (exit, out, err)
    }

    fn contains(bytes: &[u8], needle: &str) -> bool {
        bytes.windows(needle.len()).any(|w| w == needle.as_bytes())
    }

    #[test]
    fn a_reply_of_15_mib_and_one_of_exactly_16_mib_are_kept_and_printed() {
        for len in [15 << 20, 16 << 20] {
            let dir = scratch(&format!("big-{len}"));
            let (address, server) = serve(Some(reply_of(len)));
            let (exit, out, err) = ask(&dir, &address, Some(OsStr::new("k")));
            assert_eq!(exit, Exit::Pass, "{}", String::from_utf8_lossy(&err));
            server.join().unwrap();
            let text_len = len - HEAD.len() - TAIL.len();
            assert_eq!(out.len(), text_len + 1);
            let record = dir.join("record");
            assert_eq!(
                fs::metadata(record.join("reply.json")).unwrap().len(),
                len as u64
            );
            fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn a_reply_of_more_than_16_mib_is_no_reply_and_the_record_stops_before_it() {
        let dir = scratch("too-large");
        let (address, server) = serve(Some(reply_of((16 << 20) + 1)));
        let (exit, out, err) = ask(&dir, &address, Some(OsStr::new("k")));
        assert_eq!(exit, Exit::Error);
        server.join().unwrap();
        assert!(out.is_empty());
        let err = String::from_utf8(err).unwrap();
        assert!(err.starts_with(&format!("{address}: ")), "{err}");
        let record = dir.join("record");
        assert!(record.join("request.json").is_file());
        assert!(!record.join("reply.json").exists());
        assert!(!record.join("record.txt").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_key_is_never_in_a_record_or_a_message() {
        let secret = "secret-key-text-0123";
        // A good call: the key is in no file of the record, and in no message.
        let dir = scratch("key-good");
        let (address, server) = serve(Some(reply_of(1 << 10)));
        let (exit, _, err) = ask(&dir, &address, Some(OsStr::new(secret)));
        assert_eq!(exit, Exit::Pass, "{}", String::from_utf8_lossy(&err));
        server.join().unwrap();
        assert!(!contains(&err, secret));
        for file in ["request.json", "reply.json", "record.txt"] {
            let bytes = fs::read(dir.join("record").join(file)).unwrap();
            assert!(!contains(&bytes, secret), "{file}");
        }
        fs::remove_dir_all(&dir).unwrap();

        // A call that fails after the key was sent: the message still names the address, and it
        // has no key in it.
        let dir = scratch("key-failed");
        let (address, server) = serve(None);
        let (exit, out, err) = ask(&dir, &address, Some(OsStr::new(secret)));
        assert_eq!(exit, Exit::Error);
        server.join().unwrap();
        assert!(out.is_empty());
        let err = String::from_utf8_lossy(&err).into_owned();
        assert!(err.starts_with(&format!("{address}: ")), "{err}");
        assert!(err.len() > address.len() + 2, "{err}");
        assert!(!err.contains(secret), "{err}");
        assert!(!dir.join("record").join("reply.json").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_missing_key_makes_no_record_folder() {
        let dir = scratch("no-key");
        let (exit, _, _) = ask(&dir, "https://example.com/v1", None);
        assert_eq!(exit, Exit::Error);
        assert!(!dir.join("record").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
