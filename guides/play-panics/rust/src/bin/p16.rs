fn main() {
    let mut f: i32 = 1;
    for n in 1..=15 {
        f *= n;
        println!("{n}! = {f}");
    }
}
