fn main() {
    let mut queue = vec!["a", "b", "c", "d"];
    for pos in [1, 3] {
        let gone = queue.remove(pos);
        println!("took {gone}, left {queue:?}");
    }
}
