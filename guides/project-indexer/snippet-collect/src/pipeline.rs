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

/// The first draft: collect every file's result, and stop at the first error.
pub fn run<F>(rx: mpsc::Receiver<PathBuf>, pool: &rayon::ThreadPool, work: F) -> io::Result<Index>
where
    F: Fn(&Path) -> io::Result<FileIndex> + Sync,
{
    pool.install(|| {
        let files: Vec<(PathBuf, FileIndex)> = rx
            .into_iter()
            .par_bridge()
            .map(|path| work(&path).map(|file| (path, file)))
            .collect::<io::Result<_>>()?;
        Ok(files
            .into_iter()
            .fold(Index::default(), |index, (path, file)| index.add(path, Ok(file))))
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
    let index = run(rx, &pool, index_file)?;
    walker.join().expect("the walker panicked")?;
    Ok(index)
}
