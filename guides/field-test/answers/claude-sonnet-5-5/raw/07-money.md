```rust
//! A money type that stores an amount as a whole number of cents in an `i64`.

use std::fmt;

/// An amount of money, stored as a whole number of cents. Amounts can be negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money {
    cents: i64,
}

/// An error from parsing or constructing a [`Money`] value.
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
            MoneyError::Invalid => f.write_str("invalid money amount"),
            MoneyError::Overflow => f.write_str("money amount out of range"),
        }
    }
}

impl std::error::Error for MoneyError {}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `unsigned_abs` handles i64::MIN without overflow.
        let magnitude = self.cents.unsigned_abs();
        let sign = if self.cents < 0 { "-" } else { "" };
        write!(f, "{}{}.{:02}", sign, magnitude / 100, magnitude % 100)
    }
}

impl Money {
    /// Creates an amount from a whole number of cents.
    pub fn from_cents(cents: i64) -> Money {
        Money { cents }
    }

    /// Returns the amount as a whole number of cents.
    pub fn cents(self) -> i64 {
        self.cents
    }

    /// Parses "12", "12.3", "12.34", "-0.05": an optional '-', one or more digits, then
    /// optionally a '.' and one or two digits. Nothing else is accepted: no '+', no spaces,
    /// no thousands separators.
    pub fn parse(s: &str) -> Result<Money, MoneyError> {
        let bytes = s.as_bytes();

        let (negative, rest) = match bytes.split_first() {
            Some((b'-', rest)) => (true, rest),
            _ => (false, bytes),
        };

        let (int_part, frac_part) = match rest.iter().position(|&b| b == b'.') {
            Some(i) => (&rest[..i], Some(&rest[i + 1..])),
            None => (rest, None),
        };

        // Validate the whole syntax before doing any arithmetic, so malformed
        // text is always reported as Invalid rather than Overflow.
        if int_part.is_empty() || !int_part.iter().all(u8::is_ascii_digit) {
            return Err(MoneyError::Invalid);
        }
        if let Some(frac) = frac_part {
            if frac.is_empty() || frac.len() > 2 || !frac.iter().all(u8::is_ascii_digit) {
                return Err(MoneyError::Invalid);
            }
        }

        let frac_cents: u128 = match frac_part {
            None => 0,
            Some(frac) => {
                let value = frac
                    .iter()
                    .fold(0u128, |acc, &b| acc * 10 + u128::from(b - b'0'));
                if frac.len() == 1 { value * 10 } else { value }
            }
        };

        let mut whole: u128 = 0;
        for &b in int_part {
            whole = whole
                .checked_mul(10)
                .and_then(|w| w.checked_add(u128::from(b - b'0')))
                .ok_or(MoneyError::Overflow)?;
        }

        let magnitude = whole
            .checked_mul(100)
            .and_then(|m| m.checked_add(frac_cents))
            .ok_or(MoneyError::Overflow)?;

        let magnitude = i128::try_from(magnitude).map_err(|_| MoneyError::Overflow)?;
        let signed = if negative { -magnitude } else { magnitude };
        let cents = i64::try_from(signed).map_err(|_| MoneyError::Overflow)?;

        Ok(Money { cents })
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
        const DENOM: i128 = 10_000;
        // |i64| * |i64| <= 2^126, which fits in an i128.
        let product = i128::from(self.cents) * i128::from(basis_points);
        let mut quotient = product / DENOM;
        let remainder = product % DENOM; // same sign as `product`
        if remainder.abs() * 2 >= DENOM {
            quotient += product.signum();
        }
        i64::try_from(quotient).ok().map(Money::from_cents)
    }

    /// Splits into `parts` amounts that add up exactly to `self` and differ by at most one
    /// cent; the larger ones (in absolute value) come first. `parts == 0` gives an empty Vec.
    pub fn split(self, parts: usize) -> Vec<Money> {
        if parts == 0 {
            return Vec::new();
        }

        let total = i128::from(self.cents);
        let n = parts as i128;
        // Truncating division: `base` rounds toward zero and `remainder` has the
        // sign of `total`, so the extra cents push values away from zero.
        let base = total / n;
        let remainder = total % n;
        let extra_count = remainder.unsigned_abs() as usize;
        let step = total.signum();

        // When parts == 1, remainder is 0 and base == total. When parts >= 2,
        // |base| <= |total| / 2, so base ± 1 always fits in an i64.
        let larger = Money::from_cents((base + step) as i64);
        let smaller = Money::from_cents(base as i64);

        let mut result = Vec::with_capacity(parts);
        result.extend(std::iter::repeat_n(larger, extra_count));
        result.extend(std::iter::repeat_n(smaller, parts - extra_count));
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(cents: i64) -> Money {
        Money::from_cents(cents)
    }

    #[test]
    fn display() {
        assert_eq!(m(1234).to_string(), "12.34");
        assert_eq!(m(-5).to_string(), "-0.05");
        assert_eq!(m(700).to_string(), "7.00");
        assert_eq!(m(0).to_string(), "0.00");
        assert_eq!(m(-100).to_string(), "-1.00");
        assert_eq!(m(i64::MIN).to_string(), "-92233720368547758.08");
        assert_eq!(m(i64::MAX).to_string(), "92233720368547758.07");
    }

    #[test]
    fn parse_valid() {
        assert_eq!(Money::parse("12"), Ok(m(1200)));
        assert_eq!(Money::parse("12.3"), Ok(m(1230)));
        assert_eq!(Money::parse("12.34"), Ok(m(1234)));
        assert_eq!(Money::parse("-0.05"), Ok(m(-5)));
        assert_eq!(Money::parse("-0"), Ok(m(0)));
        assert_eq!(Money::parse("007.10"), Ok(m(710)));
        assert_eq!(Money::parse("92233720368547758.07"), Ok(m(i64::MAX)));
        assert_eq!(Money::parse("-92233720368547758.08"), Ok(m(i64::MIN)));
    }

    #[test]
    fn parse_invalid() {
        for s in [
            "", "-", "+1", " 1", "1 ", "1,000", "12.", ".5", "-.5", "1.234", "1.2.3", "--1",
            "1e3", "abc", "1.-2", "١",
        ] {
            assert_eq!(Money::parse(s), Err(MoneyError::Invalid), "{s:?}");
        }
    }

    #[test]
    fn parse_overflow() {
        assert_eq!(Money::parse("92233720368547758.08"), Err(MoneyError::Overflow));
        assert_eq!(Money::parse("-92233720368547758.09"), Err(MoneyError::Overflow));
        assert_eq!(
            Money::parse("999999999999999999999999999999999999999999999"),
            Err(MoneyError::Overflow)
        );
    }

    #[test]
    fn add_sub() {
        assert_eq!(m(100).checked_add(m(23)), Some(m(123)));
        assert_eq!(m(i64::MAX).checked_add(m(1)), None);
        assert_eq!(m(100).checked_sub(m(123)), Some(m(-23)));
        assert_eq!(m(i64::MIN).checked_sub(m(1)), None);
    }

    #[test]
    fn rates() {
        assert_eq!(m(1000).apply_rate(2_500), Some(m(250)));
        // 0.5 cent rounds away from zero.
        assert_eq!(m(1).apply_rate(5_000), Some(m(1)));
        assert_eq!(m(-1).apply_rate(5_000), Some(m(-1)));
        assert_eq!(m(1).apply_rate(4_999), Some(m(0)));
        assert_eq!(m(-1).apply_rate(4_999), Some(m(0)));
        assert_eq!(m(3).apply_rate(-5_000), Some(m(-2)));
        assert_eq!(m(i64::MAX).apply_rate(10_000), Some(m(i64::MAX)));
        assert_eq!(m(i64::MAX).apply_rate(20_000), None);
        assert_eq!(m(i64::MIN).apply_rate(-10_000), None);
    }

    #[test]
    fn splitting() {
        assert_eq!(m(100).split(0), vec![]);
        assert_eq!(m(100).split(3), vec![m(34), m(33), m(33)]);
        assert_eq!(m(-100).split(3), vec![m(-34), m(-33), m(-33)]);
        assert_eq!(m(2).split(3), vec![m(1), m(1), m(0)]);
        assert_eq!(m(i64::MIN).split(1), vec![m(i64::MIN)]);
        let parts = m(i64::MIN).split(7);
        assert_eq!(parts.iter().map(|p| i128::from(p.cents())).sum::<i128>(), i128::from(i64::MIN));
    }
}
```