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
    // The second part of each command that finds tests. A new language needs its entry here, or
    // its tests are missing from each approval, from `chips shown`, and from the question of the
    // folder chips.byhand, which then says that no test has the tag.
    let finders: [chips_tests::Finder; 4] = [
        chips_tests::tests_for,
        chips_rust_tests::tests_for,
        chips_dotnet_tests::tests_for,
        chips_python_tests::tests_for,
    ];
    // The tests are read one time, and the two gate questions that need them share the result.
    let tests = chips_approvals::SharedTests::new(&finders);
    let approvals = chips_approvals::Approvals { tests: &tests };
    let how_shown = chips_shown::HowShown { tests: &tests };
    let approval = chips_approvals::Approval { finders: &finders };
    let trace = chips_trace::Trace { finders: &finders };
    let check_trace = chips_trace::CheckTrace { finders: &finders };
    let graph = chips_graph::Graph { finders: &finders };
    let touched = chips_touched::Touched { finders: &finders };
    let audit_request = chips_audits::AuditRequest { finders: &finders };
    let audit = chips_audits::Audit { finders: &finders };
    let shown = chips_shown::Shown { finders: &finders };
    // The gate questions of this build. The full gate asks each one before it answers.
    let questions: [&dyn GateQuestion; 3] = [&chips_debts::Debts, &approvals, &how_shown];
    let full_gate = chips_full_gate::FullGate {
        questions: &questions,
    };
    let plugins: [&dyn Plugin; 32] = [
        &hash::Hash,
        &hash_list::HashList,
        &verify::Verify,
        &read::ReadRequirement,
        &evidence::Evidence,
        &receipt::Receipt,
        &verify_receipt::VerifyReceipt,
        &check::CheckCommand,
        &chips_find::Find,
        &chips_lost::Lost,
        &chips_lock::Save,
        &chips_gate::Gate,
        &chips_chain::Chain,
        &chips_check_run::CheckRun,
        &chips_waivers::GateWithWaivers,
        &full_gate,
        &chips_tests::Tests,
        &chips_rust_tests::RustTests,
        &chips_dotnet_tests::DotnetTests,
        &chips_python_tests::PythonTests,
        &chips_verdicts::Verdicts,
        &chips_words::Words,
        &approval,
        &trace,
        &check_trace,
        &graph,
        &touched,
        &chips_ask::Ask,
        &chips_ask::Reply,
        &audit_request,
        &audit,
        &shown,
    ];
    chips_plugin::main(env!("CARGO_PKG_VERSION"), &plugins)
}
