//! The same sums in whole cents, with tinymoney.
use tinymoney::{Amount, Currency, Error, Money};

fn main() -> Result<(), Error> {
    let price = Money::parse("1.15", Currency::Usd)?;
    println!("$1.15 in cents: {}", price.amount().minor());

    let call = Money::parse("0.03", Currency::Usd)?;
    let mut total = Money::new(Amount::ZERO, Currency::Usd);
    for _ in 0..1_000_000 {
        total = total.checked_add(call)?;
    }
    println!("a million calls at $0.03: {total}");
    println!("in cents, for the invoice: {}", total.amount().minor());
    Ok(())
}
