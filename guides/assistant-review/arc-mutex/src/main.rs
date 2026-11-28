use std::sync::{Arc, Mutex};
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
    let results = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();
    for file in files {
        let results = Arc::clone(&results);
        handles.push(thread::spawn(move || {
            results.lock().unwrap().push(checksum(file));
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    let results = results.lock().unwrap();
    // Rounded down to 50 ms, so small delays do not show.
    println!("{} files in {} ms", results.len(), start.elapsed().as_millis() / 50 * 50);
}
