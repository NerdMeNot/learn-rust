use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    thread,
};

use crate::{
    index::{self, FileStats},
    report::Index,
    walk,
};

/// `jobs` worker threads take paths from one channel and write every word straight
/// into one shared index.
pub fn index_tree(root: &Path, jobs: usize) -> io::Result<Index> {
    let (tx, rx) = mpsc::sync_channel::<PathBuf>(64);
    // A Receiver has one owner, so the workers take turns with it behind a Mutex.
    let paths = Arc::new(Mutex::new(rx));
    let shared = Arc::new(Mutex::new(Index::default()));

    let mut workers = Vec::new();
    for _ in 0..jobs {
        let paths = Arc::clone(&paths);
        let shared = Arc::clone(&shared);
        workers.push(thread::spawn(move || {
            loop {
                // The guard is a temporary, so the lock is released at the end of this line.
                let Ok(path) = paths.lock().unwrap().recv() else { break };
                let text = match fs::read_to_string(&path) {
                    Ok(text) => text,
                    Err(e) => {
                        shared.lock().unwrap().files.insert(path, Err(e));
                        continue;
                    }
                };
                let mut words = 0;
                for word in index::words(&text) {
                    *shared.lock().unwrap().words.entry(word).or_insert(0) += 1;
                    words += 1;
                }
                let stats = FileStats { lines: text.lines().count(), words, bytes: text.len() };
                shared.lock().unwrap().files.insert(path, Ok(stats));
            }
        }));
    }

    let walked = walk::walk(root, &tx);
    drop(tx); // the last sender: dropping it closes the channel, and `recv` returns Err
    for worker in workers {
        worker.join().expect("a worker panicked");
    }
    walked?;

    let shared = Arc::into_inner(shared).expect("every worker has finished");
    Ok(shared.into_inner().unwrap())
}
