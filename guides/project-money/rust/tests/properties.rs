//! Properties that must hold for every amount, checked on random inputs by proptest.
use std::num::NonZeroU32;

use proptest::prelude::*;
use tinymoney::{Amount, Currency, Money};

proptest! {
    /// However an amount is split, the shares add up to it and differ by at most one minor unit.
    #[test]
    fn a_split_keeps_every_minor_unit(minor in any::<i64>(), parts in 1_u32..=1000) {
        let money = Money::new(Amount::from_minor(minor), Currency::Usd);
        let shares = money.split(NonZeroU32::new(parts).unwrap());
        prop_assert_eq!(shares.len(), parts as usize);
        let cents: Vec<i64> = shares.iter().map(|m| m.amount().minor()).collect();
        // Added up in i128, so the check itself cannot overflow.
        let sum: i128 = cents.iter().map(|&c| i128::from(c)).sum();
        prop_assert_eq!(sum, i128::from(minor));
        let (min, max) = (cents.iter().min().unwrap(), cents.iter().max().unwrap());
        prop_assert!(max - min <= 1, "shares {:?}", cents);
    }

    /// What `Display` prints, `parse` reads back as the same money.
    #[test]
    fn display_and_parse_round_trip(minor in any::<i64>(), yen in any::<bool>()) {
        let currency = if yen { Currency::Jpy } else { Currency::Usd };
        let money = Money::new(Amount::from_minor(minor), currency);
        let shown = money.to_string();
        let number = shown.split_once(' ').unwrap().1;
        prop_assert_eq!(Money::parse(number, currency), Ok(money));
    }
}
