//! The default build of chips. The list below is all that is in it.

mod check;
mod evidence;
mod hash;
mod hash_list;
mod read;
mod receipt;
mod verify;
mod verify_receipt;

use chips_plugin::Plugin;
use std::process::ExitCode;

fn main() -> ExitCode {
    let plugins: [&dyn Plugin; 18] = [
        &hash::Hash,
        &hash_list::HashList,
        &verify::Verify,
        &read::ReadRequirement,
        &evidence::Evidence,
        &receipt::Receipt,
        &verify_receipt::VerifyReceipt,
        &check::CheckCommand,
        &chips_find::Find,
        &chips_lock::Save,
        &chips_gate::Gate,
        &chips_waivers::GateWithWaivers,
        &chips_tests::Tests,
        &chips_rust_tests::RustTests,
        &chips_dotnet_tests::DotnetTests,
        &chips_python_tests::PythonTests,
        &chips_verdicts::Verdicts,
        &chips_words::Words,
    ];
    chips_plugin::main(env!("CARGO_PKG_VERSION"), &plugins)
}
