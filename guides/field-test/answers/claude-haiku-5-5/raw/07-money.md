```rust
use std::fmt;

/// An amount of money, stored as a whole number of cents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money {
    cents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoneyError {
    /// The text is not an amount.
    Invalid,
    /// The amount does not fit in an i64 number of cents.
    Overflow,
}

impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoneyError::Invalid => f.write_str("invalid amount"),
            MoneyError::Overflow => f.write_str("amount overflows"),
        }
    }
}

impl std::error::Error for MoneyError {}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // unsigned_abs avoids overflow for i64::MIN.
        let magnitude = self.cents.unsigned_abs();
        if self.cents < 0 {
            f.write_str("-")?;
        }
        write!(f, "{}.{:02}", magnitude / 100, magnitude % 100)
    }
}

impl Money {
    pub fn from_cents(cents: i64) -> Money {
        Money { cents }
    }

    pub fn cents(self) -> i64 {
        self.cents
    }

    /// Parses "12", "12.3", "12.34", "-0.05": an optional '-', one or more digits, then
    /// optionally a '.' and one or two digits. Nothing else is accepted.
    pub fn parse(s: &str) -> Result<Money, MoneyError> {
        let (negative, rest) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s),
        };

        let (whole_text, frac_text) = match rest.split_once('.') {
            Some((whole, frac)) => (whole, Some(frac)),
            None => (rest, None),
        };

        if whole_text.is_empty() || !whole_text.bytes().all(|b| b.is_ascii_digit()) {
            return Err(MoneyError::Invalid);
        }

        let frac: i128 = match frac_text {
            None => 0,
            Some(f) => {
                if f.is_empty() || f.len() > 2 || !f.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(MoneyError::Invalid);
                }
                let digits = f
                    .bytes()
                    .fold(0i128, |acc, b| acc * 10 + i128::from(b - b'0'));
                // "3" means 30 cents, "34" means 34 cents.
                if f.len() == 1 { digits * 10 } else { digits }
            }
        };

        // Any i128 overflow here implies a value far beyond the i64 range.
        let mut whole: i128 = 0;
        for b in whole_text.bytes() {
            whole = whole
                .checked_mul(10)
                .and_then(|w| w.checked_add(i128::from(b - b'0')))
                .ok_or(MoneyError::Overflow)?;
        }

        let magnitude = whole
            .checked_mul(100)
            .and_then(|c| c.checked_add(frac))
            .ok_or(MoneyError::Overflow)?;
        let signed = if negative { -magnitude } else { magnitude };

        i64::try_from(signed)
            .map(Money::from_cents)
            .map_err(|_| MoneyError::Overflow)
    }

    /// None on overflow.
    pub fn checked_add(self, other: Money) -> Option<Money> {
        self.cents.checked_add(other.cents).map(Money::from_cents)
    }

    /// None on overflow.
    pub fn checked_sub(self, other: Money) -> Option<Money> {
        self.cents.checked_sub(other.cents).map(Money::from_cents)
    }

    /// Multiplies by a rate in basis points (1 bp = 0.01%, so 2_500 is 25%), rounding to
    /// the nearest cent, halves away from zero. None if the result does not fit.
    pub fn apply_rate(self, basis_points: i64) -> Option<Money> {
        // Both factors are i64, so the product always fits in i128.
        let product = i128::from(self.cents) * i128::from(basis_points);
        let magnitude = product.unsigned_abs();

        let mut quotient = magnitude / 10_000;
        if (magnitude % 10_000) * 2 >= 10_000 {
            quotient += 1;
        }

        let quotient = quotient as i128; // at most ~2^126 / 10^4, so this fits
        let signed = if product < 0 { -quotient } else { quotient };
        i64::try_from(signed).ok().map(Money::from_cents)
    }

    /// Splits into `parts` amounts that add up exactly to `self` and differ by at most one
    /// cent; the larger ones (in absolute value) come first. `parts == 0` gives an empty Vec.
    pub fn split(self, parts: usize) -> Vec<Money> {
        if parts == 0 {
            return Vec::new();
        }

        let n = parts as u128;
        let magnitude = u128::from(self.cents.unsigned_abs());
        let sign: i128 = if self.cents < 0 { -1 } else { 1 };

        let base = magnitude / n;
        // The remainder is less than `parts`, so it fits in usize.
        let extra = (magnitude % n) as usize;

        (0..parts)
            .map(|i| {
                let mag = if i < extra { base + 1 } else { base };
                // mag never exceeds |self.cents|, so the cast back to i64 is exact.
                Money::from_cents((sign * mag as i128) as i64)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cents_of(v: Vec<Money>) -> Vec<i64> {
        v.into_iter().map(Money::cents).collect()
    }

    #[test]
    fn parse_valid_forms() {
        assert_eq!(Money::parse("12").unwrap().cents(), 1200);
        assert_eq!(Money::parse("12.3").unwrap().cents(), 1230);
        assert_eq!(Money::parse("12.34").unwrap().cents(), 1234);
        assert_eq!(Money::parse("-0.05").unwrap().cents(), -5);
        assert_eq!(Money::parse("00.10").unwrap().cents(), 10);
        assert_eq!(Money::parse("-92233720368547758.08").unwrap().cents(), i64::MIN);
    }

    #[test]
    fn parse_invalid_forms() {
        for s in ["", "-", "+1", " 1", "1 ", "1.", ".5", "1.234", "1,000", "1e3", "--1"] {
            assert_eq!(Money::parse(s), Err(MoneyError::Invalid), "input {s:?}");
        }
    }

    #[test]
    fn parse_overflow() {
        assert_eq!(
            Money::parse("92233720368547758.08"),
            Err(MoneyError::Overflow)
        );
        assert_eq!(
            Money::parse("99999999999999999999999999999999999999999999"),
            Err(MoneyError::Overflow)
        );
    }

    #[test]
    fn display() {
        assert_eq!(Money::from_cents(1234).to_string(), "12.34");
        assert_eq!(Money::from_cents(-5).to_string(), "-0.05");
        assert_eq!(Money::from_cents(700).to_string(), "7.00");
        assert_eq!(Money::from_cents(0).to_string(), "0.00");
        assert_eq!(
            Money::from_cents(i64::MIN).to_string(),
            "-92233720368547758.08"
        );
    }

    #[test]
    fn checked_arithmetic() {
        let a = Money::from_cents(i64::MAX);
        assert_eq!(a.checked_add(Money::from_cents(1)), None);
        assert_eq!(Money::from_cents(i64::MIN).checked_sub(Money::from_cents(1)), None);
        assert_eq!(
            Money::from_cents(5).checked_sub(Money::from_cents(7)),
            Some(Money::from_cents(-2))
        );
    }

    #[test]
    fn apply_rate_rounding() {
        assert_eq!(Money::from_cents(1234).apply_rate(10_000), Some(Money::from_cents(1234)));
        assert_eq!(Money::from_cents(1000).apply_rate(2_500), Some(Money::from_cents(250)));
        // 0.25 cents rounds to 0; 0.5 cents rounds away from zero.
        assert_eq!(Money::from_cents(1).apply_rate(2_500), Some(Money::from_cents(0)));
        assert_eq!(Money::from_cents(1).apply_rate(5_000), Some(Money::from_cents(1)));
        assert_eq!(Money::from_cents(-1).apply_rate(5_000), Some(Money::from_cents(-1)));
        assert_eq!(Money::from_cents(i64::MAX).apply_rate(20_000), None);
    }

    #[test]
    fn split_distributes_remainder_first() {
        assert_eq!(cents_of(Money::from_cents(10).split(3)), vec![4, 3, 3]);
        assert_eq!(cents_of(Money::from_cents(-10).split(3)), vec![-4, -3, -3]);
        assert_eq!(cents_of(Money::from_cents(0).split(4)), vec![0, 0, 0, 0]);
        assert_eq!(cents_of(Money::from_cents(7).split(1)), vec![7]);
        assert!(Money::from_cents(7).split(0).is_empty());

        let parts = Money::from_cents(-1001).split(7);
        let total: i64 = parts.iter().map(|m| m.cents()).sum();
        assert_eq!(total, -1001);
    }
}
```