//! Money as f64 dollars, the way most programs start.
fn main() {
    println!("0.1 + 0.2 = {}", 0.1 + 0.2);

    let price = 1.15;
    println!("$1.15 in cents: {}", (price * 100.0) as i64);

    // A million API calls at $0.03 each.
    let mut total = 0.0;
    for _ in 0..1_000_000 {
        total += 0.03;
    }
    println!("a million calls at $0.03: {total}");
    println!("printed with two decimals: {total:.2}");
    println!("equal to 30000.0: {}", total == 30000.0);
    println!("in cents, for the invoice: {}", (total * 100.0) as i64);

    // Rounding to cents, two ways.
    println!("2.675 to two decimals: {:.2}", 2.675);
    println!("1.005 to two decimals: {:.2}", 1.005);
    println!("2.5_f64.round(): {}", 2.5_f64.round());
}
