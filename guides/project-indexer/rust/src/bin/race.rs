//! Times the indexer with different thread counts: `race <dir> <threads>...`. Each count
//! runs five times, in turns, and the medians are compared with the first count's.
use std::{path::PathBuf, time::Instant};

use indexer::{pipeline, report};

fn main() {
    let mut args = std::env::args().skip(1);
    let root = PathBuf::from(args.next().expect("usage: race <dir> <threads>..."));
    let counts: Vec<usize> = args.map(|a| a.parse().expect("a thread count")).collect();

    // One run first, so every timed run finds the files in the page cache.
    let expected = report::render(&pipeline::index_tree(&root, counts[0]).unwrap());
    let mut times = vec![Vec::new(); counts.len()];
    let mut same = true;
    for _round in 0..5 {
        for (i, &threads) in counts.iter().enumerate() {
            let start = Instant::now();
            let index = pipeline::index_tree(&root, threads).unwrap();
            times[i].push(start.elapsed());
            same &= report::render(&index) == expected;
        }
    }

    let median = |t: &mut Vec<_>| {
        t.sort();
        t[t.len() / 2]
    };
    let base = median(&mut times[0]);
    println!("{} threads: the baseline", counts[0]);
    for (i, &threads) in counts.iter().enumerate().skip(1) {
        let ratio = median(&mut times[i]).as_secs_f64() / base.as_secs_f64();
        if ratio >= 1.0 {
            println!("{threads} threads: {ratio:.1}x as long as {}", counts[0]);
        } else {
            println!("{threads} threads: {:.1}x as fast as {}", 1.0 / ratio, counts[0]);
        }
    }
    println!("same index on every run: {}", if same { "yes" } else { "no" });
}
