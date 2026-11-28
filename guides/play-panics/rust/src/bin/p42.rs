fn percent(part: u32, whole: u32) -> u32 {
    debug_assert!(part <= whole, "{part} of {whole}");
    part * 100 / whole
}

fn main() {
    println!("{}%", percent(3, 4));
    println!("{}%", percent(5, 4));
}
