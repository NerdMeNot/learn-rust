use std::{
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    thread,
};

use crate::{index, report::Index, walk};

/// `jobs` worker threads take paths from one channel. Each counts its files into an index
/// of its own and hands it back when the channel closes; the indexes are merged at the end.
pub fn index_tree(root: &Path, jobs: usize) -> io::Result<Index> {
    let (tx, rx) = mpsc::sync_channel::<PathBuf>(64);
    // A Receiver has one owner, so the workers take turns with it behind a Mutex.
    let paths = Arc::new(Mutex::new(rx));

    let mut workers = Vec::new();
    for _ in 0..jobs {
        let paths = Arc::clone(&paths);
        workers.push(thread::spawn(move || {
            let mut mine = Index::default();
            loop {
                // The guard is a temporary, so the lock is released at the end of this line.
                let Ok(path) = paths.lock().unwrap().recv() else { break };
                let result = index::index_file(&path);
                mine = mine.add(path, result);
            }
            mine
        }));
    }

    let walked = walk::walk(root, &tx);
    drop(tx); // the last sender: dropping it closes the channel, and `recv` returns Err
    let mut index = Index::default();
    for worker in workers {
        index = index.merge(worker.join().expect("a worker panicked"));
    }
    walked?;
    Ok(index)
}
