//! The commands of day 24. `chips ask <address> <request> <record>` sends the bytes of one request
//! to a model, keeps a record of the call, and prints the text of the reply when it is complete.
//! `chips reply <record>` checks a record and prints the same text again. It sends nothing.
//!
//! A reply is not an answer: chips does not say that its text is true. `chips reply` checks only
//! that the record has the six lines of its form, that the two files have the fingerprints that the
//! record gives, and that the reply is complete. A person can write a record by hand, and chips
//! cannot tell.

mod address;
mod ask;
mod call;
mod key;
mod record;
mod reply;
mod text;

pub use reply::{Kept, read_kept, reply_text};

use chips_plugin::{Exit, Plugin};
use std::ffi::OsString;
use std::io::{self, Write};

/// The version of the service, which chips sends in the header `anthropic-version`, and writes in
/// each record.
const VERSION: &str = "2026-10-21";

/// The largest file that chips reads, and the largest reply: 16 MiB.
const MAX_FILE: usize = 16 << 20;

/// The words of the command line of `chips ask`, as the help and the usage show them.
const ASK_USAGE: &str = "chips ask <address> <request> <record>";

/// The words of the command line of `chips reply`.
const REPLY_USAGE: &str = "chips reply <record>";

/// The plugin of `chips ask`.
pub struct Ask;

impl Plugin for Ask {
    fn name(&self) -> &'static str {
        "ask"
    }

    fn summary(&self) -> &'static str {
        "Send one request to a model, keep its record, and print the text of a complete reply"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {ASK_USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let key = std::env::var_os(key::VARIABLE);
        ask::run(args, key.as_deref(), out, err)
    }
}

/// The plugin of `chips reply`.
pub struct Reply;

impl Plugin for Reply {
    fn name(&self) -> &'static str {
        "reply"
    }

    fn summary(&self) -> &'static str {
        "Check a record of a call to a model, and print the text of its reply again"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        if let [arg] = args
            && arg == "--help"
        {
            writeln!(out, "Usage: {REPLY_USAGE}\n\n{}", self.summary())?;
            return Ok(Exit::Pass);
        }
        let [record] = args else {
            writeln!(err, "chips: usage: {REPLY_USAGE}")?;
            return Ok(Exit::Usage);
        };
        reply::check(record, out, err)
    }
}
