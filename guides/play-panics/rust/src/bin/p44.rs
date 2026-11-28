fn main() {
    for exp in [5, 9, 10] {
        let n = 10u32.checked_pow(exp).unwrap();
        println!("10^{exp} = {n}");
    }
}
