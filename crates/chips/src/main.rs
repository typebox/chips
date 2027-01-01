//! The default build of chips. The list below is all that is in it.

mod check;
mod evidence;
mod hash;
mod hash_list;
mod read;
mod receipt;
mod verify;
mod verify_receipt;

use chips_plugin::{GateQuestion, Plugin};
use std::process::ExitCode;

fn main() -> ExitCode {
    // The gate questions of this build. The full gate asks each one before it answers.
    let questions: [&dyn GateQuestion; 1] = [&chips_debts::Debts];
    let full_gate = chips_full_gate::FullGate {
        questions: &questions,
    };
    let plugins: [&dyn Plugin; 19] = [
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
        &full_gate,
        &chips_tests::Tests,
        &chips_rust_tests::RustTests,
        &chips_dotnet_tests::DotnetTests,
        &chips_python_tests::PythonTests,
        &chips_verdicts::Verdicts,
        &chips_words::Words,
    ];
    chips_plugin::main(env!("CARGO_PKG_VERSION"), &plugins)
}
