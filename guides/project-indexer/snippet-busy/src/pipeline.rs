use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, TryLockError,
        atomic::{AtomicUsize, Ordering::Relaxed},
        mpsc,
    },
    thread,
};

use crate::{
    index::{self, FileStats},
    report::Index,
    walk,
};

/// How many times the workers locked the index, and how many of those times another
/// worker already held it. Each worker counts for itself and adds its counts at the end.
pub static LOCKS: AtomicUsize = AtomicUsize::new(0);
pub static BUSY: AtomicUsize = AtomicUsize::new(0);

/// `Mutex::lock`, counted: `try_lock` first, and if the index is taken, wait as before.
fn lock<'a>(index: &'a Mutex<Index>, locks: &mut usize, busy: &mut usize) -> MutexGuard<'a, Index> {
    *locks += 1;
    match index.try_lock() {
        Ok(guard) => guard,
        Err(TryLockError::WouldBlock) => {
            *busy += 1;
            index.lock().unwrap()
        }
        Err(TryLockError::Poisoned(e)) => panic!("{e}"),
    }
}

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
            let (mut locks, mut busy) = (0, 0);
            loop {
                // The guard is a temporary, so the lock is released at the end of this line.
                let Ok(path) = paths.lock().unwrap().recv() else { break };
                let text = match fs::read_to_string(&path) {
                    Ok(text) => text,
                    Err(e) => {
                        lock(&shared, &mut locks, &mut busy).files.insert(path, Err(e));
                        continue;
                    }
                };
                let mut words = 0;
                for word in index::words(&text) {
                    *lock(&shared, &mut locks, &mut busy).words.entry(word).or_insert(0) += 1;
                    words += 1;
                }
                let stats = FileStats { lines: text.lines().count(), words, bytes: text.len() };
                lock(&shared, &mut locks, &mut busy).files.insert(path, Ok(stats));
            }
            LOCKS.fetch_add(locks, Relaxed);
            BUSY.fetch_add(busy, Relaxed);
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
