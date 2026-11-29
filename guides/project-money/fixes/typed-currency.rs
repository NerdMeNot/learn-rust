//! What if the currency were part of the type? One newtype per currency.
use std::ops::Add;

use tinymoney::Amount;

#[derive(Debug, Clone, Copy)]
struct Usd(Amount);

#[derive(Debug, Clone, Copy)]
struct Eur(Amount);

impl Add for Usd {
    type Output = Usd;

    fn add(self, other: Usd) -> Usd {
        // A real one would check for overflow, as tinymoney's checked_add does.
        Usd(Amount::from_minor(self.0.minor() + other.0.minor()))
    }
}

fn main() {
    let price = Usd(Amount::from_minor(1999));
    let fee = Eur(Amount::from_minor(250));
    let total = price + fee;
    println!("{total:?}");
}
