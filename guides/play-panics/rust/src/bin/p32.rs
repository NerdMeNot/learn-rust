fn main() {
    let mut n = 255u32;
    let mut out = String::new();
    while n > 0 {
        out.insert(0, char::from_digit(n % 16, 10).unwrap());
        n /= 16;
    }
    println!("{out}");
}
