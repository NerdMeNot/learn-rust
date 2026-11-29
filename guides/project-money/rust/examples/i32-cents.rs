//! Three invoices of $10,000,000.00, added up as i32 cents.
use std::hint::black_box;

fn main() {
    // black_box hides the value from the compiler, as if it came from a file.
    let invoice: i32 = black_box(1_000_000_000);
    let total = invoice + invoice + invoice;
    println!(
        "total: {total} cents, or ${}.{:02}",
        total / 100,
        (total % 100).abs()
    );
}
