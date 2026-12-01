//! Repository tooling, run as `cargo xtask <task>`.

use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <task>

tasks:
  check-spec <spec.md>...   check that each spec follows docs/spec-template.md";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((task, paths)) if task == "check-spec" && !paths.is_empty() => check_spec(paths),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn check_spec(paths: &[String]) -> ExitCode {
    let mut ok = true;
    for path in paths {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("{path}: {error}");
                ok = false;
                continue;
            }
        };
        if let Err(errors) = xtask::spec::parse(&text) {
            ok = false;
            for error in errors {
                eprintln!("{path}:{error}");
            }
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
