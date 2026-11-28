fn main() {
    let mut level: i32 = 3;
    for delta in [5, -2, -7] {
        level += delta;
        let count = u32::try_from(level).unwrap();
        println!("level {count}");
    }
}
