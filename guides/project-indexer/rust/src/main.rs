use std::{path::PathBuf, process::ExitCode};

use indexer::{pipeline, report};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(root) = args.next().map(PathBuf::from) else {
        eprintln!("usage: indexer <dir> [threads]");
        return ExitCode::from(2);
    };
    // Rayon reads 0 threads as "pick for me", so refuse it here rather than surprise anyone.
    let threads = match args.next() {
        None => 4,
        Some(text) => match text.parse::<usize>() {
            Ok(n) if n > 0 => n,
            _ => {
                eprintln!("threads must be a positive number, not {text:?}");
                return ExitCode::from(2);
            }
        },
    };

    let index = match pipeline::index_tree(&root, threads) {
        Ok(index) => index,
        Err(e) => {
            eprintln!("cannot read {}: {e}", root.display());
            return ExitCode::FAILURE;
        }
    };
    let (text, failed) = report::render(&index);
    print!("{text}");
    if failed > 0 { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
