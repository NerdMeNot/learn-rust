//! The binary: parses each command-line argument as a setting and prints it.
//! The work is in the library (`src/lib.rs`), where the tests can reach it.

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut status = ExitCode::SUCCESS;
    for arg in std::env::args().skip(1) {
        match rust_ai_starter::parse_setting(&arg) {
            Ok(setting) => println!("{} = {}", setting.key, setting.value),
            Err(err) => {
                eprintln!("error: {err}");
                status = ExitCode::FAILURE;
            }
        }
    }
    status
}
