use std::thread;
use std::time::{Duration, Instant};

fn checksum(file: &str) -> (String, u32) {
    // Stands in for reading and hashing a file: 100 ms of work.
    thread::sleep(Duration::from_millis(100));
    (file.to_string(), file.bytes().map(u32::from).sum())
}

fn main() {
    let start = Instant::now();
    let files = ["a.log", "b.log", "c.log", "d.log"];
    // Each thread owns its result and hands it back when it is joined.
    let results: Vec<(String, u32)> = thread::scope(|s| {
        let handles: Vec<_> = files.iter().map(|file| s.spawn(|| checksum(file))).collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    // Rounded down to 50 ms, so small delays do not show.
    println!("{} files in {} ms", results.len(), start.elapsed().as_millis() / 50 * 50);
    println!("{results:?}");
}
