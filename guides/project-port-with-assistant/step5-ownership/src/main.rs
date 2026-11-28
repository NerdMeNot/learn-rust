use std::env;
use std::error::Error;
use std::process::ExitCode;

use orders::{read_rows, report, summarise};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        eprintln!("usage: orders FILE");
        return ExitCode::from(2);
    };
    match read_rows(&path) {
        Ok(rows) => {
            let (customers, skipped) = summarise(rows);
            print!("{}", report(&customers, skipped));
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
