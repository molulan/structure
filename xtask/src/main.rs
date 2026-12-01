//! Repository tooling, run as `cargo xtask <task>`.

use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <task>

tasks: none yet";

fn main() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::FAILURE
}
