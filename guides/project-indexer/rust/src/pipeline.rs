use std::{
    io,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};

use rayon::prelude::*;

use crate::{
    index::{FileIndex, index_file},
    report::Index,
    walk,
};

/// Takes paths from `rx` until the channel closes and runs `work` on each, on the pool's
/// threads. Each thread folds its files into an index of its own; the indexes are merged
/// at the end, so the threads never share one.
pub fn run<F>(rx: mpsc::Receiver<PathBuf>, pool: &rayon::ThreadPool, work: F) -> Index
where
    F: Fn(&Path) -> io::Result<FileIndex> + Sync,
{
    pool.install(|| {
        rx.into_iter()
            .par_bridge()
            .map(|path| {
                let result = work(&path);
                (path, result)
            })
            .fold(Index::default, |index, (path, result)| index.add(path, result))
            .reduce(Index::default, Index::merge)
    })
}

/// The whole indexer: one thread walks the tree into a bounded channel, `jobs` threads
/// read and count.
pub fn index_tree(root: &Path, jobs: usize) -> io::Result<Index> {
    let pool =
        rayon::ThreadPoolBuilder::new().num_threads(jobs).build().map_err(io::Error::other)?;
    let (tx, rx) = mpsc::sync_channel(64);
    let root = root.to_path_buf();
    let walker = thread::spawn(move || walk::walk(root, tx));
    let index = run(rx, &pool, index_file);
    walker.join().expect("the walker panicked")?;
    Ok(index)
}

#[cfg(test)]
mod tests {
    use std::{
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering::SeqCst},
        },
        time::Duration,
    };

    use super::*;
    use crate::report::render;

    fn names(n: usize) -> Vec<PathBuf> {
        (0..n).map(|i| PathBuf::from(format!("f{i:02}"))).collect()
    }

    /// A channel of `capacity` that a thread fills with `n` names.
    fn feed(n: usize, capacity: usize) -> mpsc::Receiver<PathBuf> {
        let (tx, rx) = mpsc::sync_channel(capacity);
        thread::spawn(move || {
            for path in names(n) {
                if tx.send(path).is_err() {
                    break;
                }
            }
        });
        rx
    }

    fn pool(threads: usize) -> rayon::ThreadPool {
        rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap()
    }

    #[test]
    fn never_more_than_the_pool_at_once() {
        let running = AtomicUsize::new(0);
        let peak = AtomicUsize::new(0);
        let index = run(feed(10, 2), &pool(3), |_| {
            let now = running.fetch_add(1, SeqCst) + 1;
            peak.fetch_max(now, SeqCst);
            thread::sleep(Duration::from_millis(20));
            running.fetch_sub(1, SeqCst);
            Ok(FileIndex::default())
        });
        assert_eq!(index.files.len(), 10);
        assert_eq!(peak.load(SeqCst), 3);
    }

    #[test]
    fn the_producer_cannot_get_far_ahead_of_the_workers() {
        let capacity = 2;
        let (tx, rx) = mpsc::sync_channel(capacity);
        let sent = Arc::new(AtomicUsize::new(0));
        let s = sent.clone();
        thread::spawn(move || {
            for path in names(10) {
                tx.send(path).unwrap();
                s.fetch_add(1, SeqCst);
            }
        });

        // One thread, so the work is the slow part. At the end of each file, how many
        // paths has the producer sent that no worker has started yet?
        let (started, worst) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let index = run(rx, &pool(1), |_| {
            let started_now = started.fetch_add(1, SeqCst) + 1;
            thread::sleep(Duration::from_millis(20));
            worst.fetch_max(sent.load(SeqCst).saturating_sub(started_now), SeqCst);
            Ok(FileIndex::default())
        });

        assert_eq!(index.files.len(), 10);
        assert_eq!(sent.load(SeqCst), 10);
        assert!(worst.load(SeqCst) <= capacity, "the producer got {} ahead", worst.load(SeqCst));
    }

    #[test]
    fn a_file_that_fails_is_one_row_not_a_lost_run() {
        let index = run(feed(10, 2), &pool(4), |path| {
            if path == Path::new("f07") {
                Err(io::Error::new(io::ErrorKind::InvalidData, "not text"))
            } else {
                Ok(FileIndex::default())
            }
        });
        let failed: Vec<&PathBuf> =
            index.files.iter().filter(|(_, r)| r.is_err()).map(|(p, _)| p).collect();
        assert_eq!(index.files.len(), 10);
        assert_eq!(failed, [Path::new("f07")]);
    }

    #[test]
    fn the_answer_does_not_depend_on_the_thread_count() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("sample");
        let one = render(&index_tree(&root, 1).unwrap());
        let sixteen = render(&index_tree(&root, 16).unwrap());
        assert_eq!(one, sixteen);
    }
}
