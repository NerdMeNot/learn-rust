fn mask(bits: u32) -> u32 {
    (1 << bits) - 1
}

fn main() {
    for bits in [4, 8, 16, 32] {
        println!("{bits} bits: {:#x}", mask(bits));
    }
}
