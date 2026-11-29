//! How often did a worker find the index locked? `busy <dir> <threads>...`
use std::{path::PathBuf, sync::atomic::Ordering::Relaxed};

use indexer::pipeline::{self, BUSY, LOCKS};

fn main() {
    let mut args = std::env::args().skip(1);
    let root = PathBuf::from(args.next().expect("usage: busy <dir> <threads>..."));
    for threads in args.map(|a| a.parse::<usize>().expect("a thread count")) {
        LOCKS.store(0, Relaxed);
        BUSY.store(0, Relaxed);
        pipeline::index_tree(&root, threads).unwrap();
        let (locks, busy) = (LOCKS.load(Relaxed), BUSY.load(Relaxed));
        let share = 100.0 * busy as f64 / locks as f64;
        println!("{threads} threads: {locks} locks, {busy} found the index taken ({share:.0}%)");
    }
}
