//! The default build of chips. The list below is all that is in it.

mod hash;
mod hash_list;
mod read;
mod verify;

use chips_plugin::Plugin;
use std::process::ExitCode;

fn main() -> ExitCode {
    let plugins: [&dyn Plugin; 4] = [
        &hash::Hash,
        &hash_list::HashList,
        &verify::Verify,
        &read::ReadRequirement,
    ];
    chips_plugin::main(env!("CARGO_PKG_VERSION"), &plugins)
}
