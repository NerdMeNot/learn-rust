fn main() {
    let tags = ["rust", "go", "🦀 crab"];
    for t in tags {
        let first = &t[0..1];
        println!("{t} starts with {first}");
    }
}
