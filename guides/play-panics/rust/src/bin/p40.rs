fn main() {
    let prices = [0.1, 0.2];
    let total: f64 = prices.iter().sum();
    println!("total: {total}");
    assert_eq!(total, 0.3);
    println!("receipt ok");
}
