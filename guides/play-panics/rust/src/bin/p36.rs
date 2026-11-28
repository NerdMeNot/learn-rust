fn main() {
    let mut pending: Vec<u32> = (1..=7).collect();
    while !pending.is_empty() {
        let batch: Vec<u32> = pending.drain(..3).collect();
        println!("sent {batch:?}");
    }
}
