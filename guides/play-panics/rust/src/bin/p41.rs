fn median(xs: &[i32]) -> i32 {
    assert!(xs.windows(2).all(|w| w[0] <= w[1]), "input must be sorted");
    xs[xs.len() / 2]
}

fn main() {
    println!("median: {}", median(&[1, 4, 9]));
    println!("median: {}", median(&[7, 2, 5]));
}
