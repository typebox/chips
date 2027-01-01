//! The command `chips dotnet-tests <folder>`: each requirement of `chips find`, with each test in C#
//! below the folders `src`, `test` and `tests` of `<folder>` whose tag names it. chips reads the tags
//! only, and it runs no test. The walk, the messages and the list are those of `chips tests`. All
//! files are read together, because a tag can need a constant of another file.

mod reader;

use chips_plugin::{Exit, Plugin};
use std::collections::HashSet;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

/// The words of the command line, as the help and the usage show them.
const USAGE: &str = "chips dotnet-tests <folder>";

/// The folders below a folder that hold the tests in C#.
const FOLDERS: [&str; 3] = ["src", "test", "tests"];

/// The plugin of `chips dotnet-tests`.
pub struct DotnetTests;

impl Plugin for DotnetTests {
    fn name(&self) -> &'static str {
        "dotnet-tests"
    }

    fn summary(&self) -> &'static str {
        "Print each requirement and each test in C# whose tag names it, below a folder"
    }

    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
        chips_tests::command(USAGE, self.summary(), args, out, err, list)
    }
}

/// Lists each requirement of `chips find` with the tests in C# that name it.
///
/// # Errors
///
/// The lines for standard error, when chips cannot give the list.
fn list(folder: &Path) -> Result<chips_tests::Listing, Vec<String>> {
    chips_tests::from_find(folder, tests_for)
}

/// The second part of [`list`]: the tests in C# of the requirements `ids`. Each file with a name
/// that ends with `.cs` below `src`, `test` or `tests` is read once, and all of them are read together.
///
/// # Errors
///
/// The lines that chips refuses, each with its path.
pub fn tests_for(
    folder: &Path,
    ids: &HashSet<&str>,
) -> Result<chips_tests::Listing, chips_tests::Wrong> {
    chips_tests::tests_of_together(folder, ids, &FOLDERS, ".cs", &reader::tagged_tests)
}
