//! The command `chips rust-tests <folder>`: each requirement of `chips find`, with each test in Rust
//! below the folders `src`, `tests` and `crates` of `<folder>` whose tag names it. chips reads the
//! tags only, and it runs no test. The walk, the messages and the list are those of `chips tests`.

mod reader;

use chips_plugin::{Exit, Plugin};
use std::collections::HashSet;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips rust-tests <folder>";

/// The folders below a folder that hold the tests in Rust.
const FOLDERS: [&str; 3] = ["src", "tests", "crates"];

/// The plugin of `chips rust-tests`.
pub struct RustTests;

impl Plugin for RustTests {
    fn name(&self) -> &'static str {
        "rust-tests"
    }

    fn summary(&self) -> &'static str {
        "Print each requirement and each test in Rust whose tag names it, below a folder"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        chips_tests::command(USAGE, self.summary(), args, out, err, list)
    }
}

/// Lists each requirement of `chips find` with the tests in Rust that name it.
///
/// # Errors
///
/// The lines for standard error, when chips cannot give the list.
fn list(folder: &Path) -> Result<chips_tests::Listing, Vec<String>> {
    chips_tests::from_find(folder, tests_for)
}

/// The second part of [`list`]: the tests in Rust of the requirements `ids`. Each file with a name
/// that ends with `.rs` below `src`, `tests` or `crates` is read once.
///
/// # Errors
///
/// The lines that chips refuses, each with its path.
pub fn tests_for(
    folder: &Path,
    ids: &HashSet<&str>,
) -> Result<chips_tests::Listing, chips_tests::Wrong> {
    chips_tests::tests_of(folder, ids, &FOLDERS, ".rs", reader::tagged_tests)
}
