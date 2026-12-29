//! The default build of chips. The list below is all that is in it.

use chips_plugin::Plugin;
use std::process::ExitCode;

fn main() -> ExitCode {
    let plugins: [&dyn Plugin; 0] = [];
    chips_plugin::main(env!("CARGO_PKG_VERSION"), &plugins)
}
