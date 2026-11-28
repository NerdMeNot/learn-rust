use std::env;
use std::error::Error;
use std::process::ExitCode;

use orders::{print_report, read_rows, summarise};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: orders FILE");
        return ExitCode::from(2);
    }
    let path = args[1].clone();
    match read_rows(path) {
        Ok(rows) => {
            let (customers, skipped) = summarise(rows);
            print_report(customers, skipped);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {}", e);
            let mut cause = e.source();
            while let Some(c) = cause {
                eprintln!("  caused by: {}", c);
                cause = c.source();
            }
            ExitCode::FAILURE
        }
    }
}
