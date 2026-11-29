use std::{path::PathBuf, process::ExitCode, thread};

use indexer::{index, report, report::Index, walk};

fn main() -> ExitCode {
    let Some(root) = std::env::args().nth(1).map(PathBuf::from) else {
        eprintln!("usage: indexer <dir>");
        return ExitCode::from(2);
    };
    let files = match walk::list_files(&root) {
        Ok(files) => files,
        Err(e) => {
            eprintln!("cannot read {}: {e}", root.display());
            return ExitCode::FAILURE;
        }
    };

    // One thread per file: start them all, then collect what each one found.
    let mut handles = Vec::new();
    for path in files {
        handles.push(thread::spawn(move || {
            let result = index::index_file(&path);
            (path, result)
        }));
    }
    let mut index = Index::default();
    for handle in handles {
        let (path, result) = handle.join().expect("a worker panicked");
        index = index.add(path, result);
    }

    let (text, failed) = report::render(&index);
    print!("{text}");
    if failed > 0 { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
