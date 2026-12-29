//! The default build of chips. The list below is all that is in it.

mod hash;
mod hash_list;

use chips_plugin::Plugin;
use std::process::ExitCode;

fn main() -> ExitCode {
    let plugins: [&dyn Plugin; 2] = [&hash::Hash, &hash_list::HashList];
    chips_plugin::main(env!("CARGO_PKG_VERSION"), &plugins)
}
