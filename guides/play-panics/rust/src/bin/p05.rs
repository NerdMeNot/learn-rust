fn top_three(sorted: &[u32]) -> &[u32] {
    &sorted[..3]
}

fn main() {
    println!("{:?}", top_three(&[23, 16, 15, 8, 4]));
    println!("{:?}", top_three(&[9, 7]));
}
