```rust
//! A money type stored as a whole number of cents in an `i64`.

use std::error::Error;
use std::fmt;

/// An amount of money, stored as a whole number of cents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money {
    cents: i64,
}

/// Errors produced when parsing or constructing money values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoneyError {
    /// The input is not a valid money amount.
    Invalid,
    /// The amount does not fit in an `i64` number of cents.
    Overflow,
}

impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoneyError::Invalid => f.write_str("invalid money amount"),
            MoneyError::Overflow => f.write_str("money amount out of range"),
        }
    }
}

impl Error for MoneyError {}

impl Money {
    /// Creates a `Money` value from a number of cents.
    pub const fn from_cents(cents: i64) -> Money {
        Money { cents }
    }

    /// Returns the amount in cents.
    pub const fn cents(self) -> i64 {
        self.cents
    }

    /// Parses a decimal string such as `"12"`, `"12.3"`, `"12.34"`, or `"-0.05"`.
    ///
    /// An optional leading `+` or `-` is accepted. The integer part is required
    /// and must consist only of ASCII digits. An optional fractional part may
    /// have one or two digits. Surrounding whitespace, thousands separators,
    /// currency symbols, and more than two decimal places are rejected.
    pub fn parse(s: &str) -> Result<Money, MoneyError> {
        let (negative, body) = match s.as_bytes().first() {
            Some(b'-') => (true, &s[1..]),
            Some(b'+') => (false, &s[1..]),
            _ => (false, s),
        };

        let (int_part, frac_part) = match body.split_once('.') {
            Some((int, frac)) => (int, Some(frac)),
            None => (body, None),
        };

        if int_part.is_empty() || !int_part.bytes().all(|b| b.is_ascii_digit()) {
            return Err(MoneyError::Invalid);
        }

        // Accumulate a non-positive magnitude so that i64::MIN can be represented.
        let mut acc: i64 = 0;
        for b in int_part.bytes() {
            let d = i64::from(b - b'0');
            acc = acc
                .checked_mul(10)
                .and_then(|v| v.checked_sub(d))
                .ok_or(MoneyError::Overflow)?;
        }
        acc = acc.checked_mul(100).ok_or(MoneyError::Overflow)?;

        if let Some(frac) = frac_part {
            if frac.is_empty()
                || frac.len() > 2
                || !frac.bytes().all(|b| b.is_ascii_digit())
            {
                return Err(MoneyError::Invalid);
            }
            let mut f = 0i64;
            for b in frac.bytes() {
                f = f * 10 + i64::from(b - b'0');
            }
            if frac.len() == 1 {
                f *= 10;
            }
            acc = acc.checked_sub(f).ok_or(MoneyError::Overflow)?;
        }

        let cents = if negative {
            acc
        } else {
            acc.checked_neg().ok_or(MoneyError::Overflow)?
        };
        Ok(Money { cents })
    }

    /// Adds two amounts, returning `None` on overflow.
    pub fn checked_add(self, other: Money) -> Option<Money> {
        self.cents.checked_add(other.cents).map(Money::from_cents)
    }

    /// Subtracts `other` from `self`, returning `None` on overflow.
    pub fn checked_sub(self, other: Money) -> Option<Money> {
        self.cents.checked_sub(other.cents).map(Money::from_cents)
    }

    /// Applies a rate in basis points (1 bp = 0.01%, so 10_000 bp = 100%).
    ///
    /// The result is rounded to the nearest cent, with ties rounded away from
    /// zero. Returns `None` if the result does not fit in an `i64`.
    pub fn apply_rate(self, basis_points: i64) -> Option<Money> {
        const DENOM: i128 = 10_000;

        let product = i128::from(self.cents) * i128::from(basis_points);
        let mut quotient = product / DENOM;
        let remainder = product % DENOM;

        if remainder.abs() * 2 >= DENOM {
            quotient += if product < 0 { -1 } else { 1 };
        }

        i64::try_from(quotient).ok().map(Money::from_cents)
    }

    /// Splits the amount into `parts` pieces whose cents sum exactly to the
    /// original amount.
    ///
    /// The pieces differ by at most one cent. Any remainder cents go to the
    /// first pieces, and the sign of the remainder follows the amount. Returns
    /// an empty `Vec` when `parts` is zero.
    pub fn split(self, parts: usize) -> Vec<Money> {
        if parts == 0 {
            return Vec::new();
        }

        let n = parts as i128;
        let total = i128::from(self.cents);
        let base = (total / n) as i64;
        let remainder = total % n;
        let sign: i64 = if remainder < 0 { -1 } else { 1 };
        let extra = remainder.unsigned_abs() as usize;

        (0..parts)
            .map(|i| {
                let adjust = if i < extra { sign } else { 0 };
                Money::from_cents(base + adjust)
            })
            .collect()
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        let abs = self.cents.unsigned_abs();
        write!(f, "{sign}{}.{:02}", abs / 100, abs % 100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid() {
        assert_eq!(Money::parse("12.34").unwrap().cents(), 1234);
        assert_eq!(Money::parse("12.5").unwrap().cents(), 1250);
        assert_eq!(Money::parse("7").unwrap().cents(), 700);
        assert_eq!(Money::parse("-0.05").unwrap().cents(), -5);
        assert_eq!(Money::parse("+3.00").unwrap().cents(), 300);
        assert_eq!(
            Money::parse("-92233720368547758.08").unwrap().cents(),
            i64::MIN
        );
    }

    #[test]
    fn parse_invalid() {
        for s in ["", "-", ".5", "1.", "1.234", "1.2.3", " 1.00", "1,000", "$1", "abc"] {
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
            Money::parse("9223372036854775807"),
            Err(MoneyError::Overflow)
        );
    }

    #[test]
    fn display() {
        assert_eq!(Money::from_cents(1234).to_string(), "12.34");
        assert_eq!(Money::from_cents(5).to_string(), "0.05");
        assert_eq!(Money::from_cents(-5).to_string(), "-0.05");
        assert_eq!(Money::from_cents(-1234).to_string(), "-12.34");
        assert_eq!(Money::from_cents(i64::MIN).to_string(), "-92233720368547758.08");
    }

    #[test]
    fn checked_arithmetic() {
        let a = Money::from_cents(i64::MAX);
        assert_eq!(a.checked_add(Money::from_cents(1)), None);
        assert_eq!(
            Money::from_cents(10).checked_sub(Money::from_cents(25)),
            Some(Money::from_cents(-15))
        );
        assert_eq!(Money::from_cents(i64::MIN).checked_sub(Money::from_cents(1)), None);
    }

    #[test]
    fn apply_rate_rounds_half_away_from_zero() {
        assert_eq!(Money::from_cents(1000).apply_rate(250), Some(Money::from_cents(25)));
        assert_eq!(Money::from_cents(1).apply_rate(5000), Some(Money::from_cents(1)));
        assert_eq!(Money::from_cents(-1).apply_rate(5000), Some(Money::from_cents(-1)));
        assert_eq!(Money::from_cents(3).apply_rate(1667), Some(Money::from_cents(1)));
        assert_eq!(Money::from_cents(-150).apply_rate(100), Some(Money::from_cents(-2)));
        assert_eq!(Money::from_cents(i64::MAX).apply_rate(20_000), None);
    }

    #[test]
    fn split_distributes_remainder() {
        let parts = Money::from_cents(10).split(3);
        assert_eq!(parts.iter().map(|m| m.cents()).collect::<Vec<_>>(), vec![4, 3, 3]);

        let parts = Money::from_cents(-10).split(3);
        assert_eq!(parts.iter().map(|m| m.cents()).collect::<Vec<_>>(), vec![-4, -3, -3]);

        assert!(Money::from_cents(10).split(0).is_empty());

        let total: i64 = Money::from_cents(-1_000_001)
            .split(7)
            .iter()
            .map(|m| m.cents())
            .sum();
        assert_eq!(total, -1_000_001);
    }
}
```