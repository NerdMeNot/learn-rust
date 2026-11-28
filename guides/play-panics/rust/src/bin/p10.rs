fn main() {
    let lines = ["12\n", "30\n"];
    let mut total = 0;
    for line in lines {
        let n: u32 = line.parse().unwrap();
        total += n;
    }
    println!("total: {total}");
}
