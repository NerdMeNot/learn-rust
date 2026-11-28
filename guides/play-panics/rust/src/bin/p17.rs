fn main() {
    let samples = ["-12", "40", "-2147483648"];
    for s in samples {
        let v: i32 = s.parse().unwrap();
        println!("|{v}| = {}", v.abs());
    }
}
