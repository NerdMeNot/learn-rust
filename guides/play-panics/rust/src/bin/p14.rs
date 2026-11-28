fn checksum(data: &[u8]) -> u8 {
    let mut sum = 0;
    for b in data {
        sum += b;
    }
    sum
}

fn main() {
    println!("{}", checksum(b"hi"));
    println!("{}", checksum(b"hello"));
}
