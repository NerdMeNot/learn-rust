fn main() {
    let words = ["kiwi", "fig", "plum"];
    let long: Vec<_> = words.iter().filter(|w| w.len() > 4).collect();
    println!("long words: {long:?}");
    println!("first: {}", long.first().unwrap());
}
