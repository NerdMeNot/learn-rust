fn main() {
    let card = "4539 1488";
    let sum: u32 = card.chars().map(|c| c.to_digit(10).unwrap()).sum();
    println!("digit sum: {sum}");
}
