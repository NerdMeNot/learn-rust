```rust
//! A money type that stores an amount as a whole number of cents in an `i64`.

use std::fmt;

/// An amount of money, stored as a whole number of cents. May be negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money {
    cents: i64,
}

/// Errors that can occur when parsing a [`Money`] amount.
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
        let abs = self.cents.unsigned_abs();
        let sign = if self.cents < 0 { "-" } else { "" };
        write!(f, "{}{}.{:02}", sign, abs / 100, abs % 100)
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
        let (negative, rest) = match s.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, s),
        };

        let (int_part, frac_part) = match rest.split_once('.') {
            Some((a, b)) => (a, Some(b)),
            None => (rest, None),
        };

        // Validate the whole syntax first, so malformed text is always `Invalid`
        // rather than `Overflow`.
        let all_digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
        if int_part.is_empty() || !all_digits(int_part) {
            return Err(MoneyError::Invalid);
        }
        if let Some(f) = frac_part {
            if f.is_empty() || f.len() > 2 || !all_digits(f) {
                return Err(MoneyError::Invalid);
            }
        }

        let mut whole: i128 = 0;
        for b in int_part.bytes() {
            whole = whole
                .checked_mul(10)
                .and_then(|w| w.checked_add(i128::from(b - b'0')))
                .ok_or(MoneyError::Overflow)?;
        }

        let frac: i128 = match frac_part {
            None => 0,
            Some(f) => {
                let bytes = f.as_bytes();
                let first = i128::from(bytes[0] - b'0');
                let second = bytes.get(1).map_or(0, |b| i128::from(b - b'0'));
                first * 10 + second
            }
        };

        let mut cents = whole
            .checked_mul(100)
            .and_then(|w| w.checked_add(frac))
            .ok_or(MoneyError::Overflow)?;
        if negative {
            cents = -cents;
        }

        i64::try_from(cents)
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
        // i64 * i64 always fits in i128.
        let product = i128::from(self.cents) * i128::from(basis_points);
        let mut quotient = product / 10_000;
        let remainder = product % 10_000;
        if remainder.abs() * 2 >= 10_000 {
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
        // Truncating division: `base` is rounded toward zero and `extra` has the same
        // sign as `total`, so the first |extra| parts get one more cent away from zero.
        let base = total / n;
        let extra = total % n;
        let bump = total.signum();
        let bumped_count = extra.unsigned_abs() as usize;

        (0..parts)
            .map(|i| {
                let value = if i < bumped_count { base + bump } else { base };
                // |value| <= |total|, so this always fits.
                Money::from_cents(value as i64)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(c: i64) -> Money {
        Money::from_cents(c)
    }

    #[test]
    fn display() {
        assert_eq!(m(1234).to_string(), "12.34");
        assert_eq!(m(-5).to_string(), "-0.05");
        assert_eq!(m(700).to_string(), "7.00");
        assert_eq!(m(0).to_string(), "0.00");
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
            "", "-", ".5", "-.5", "12.", "12.345", "+1", " 1", "1 ", "1,000", "1.2.3", "--1",
            "1e3", "١٢",
        ] {
            assert_eq!(Money::parse(s), Err(MoneyError::Invalid), "{s:?}");
        }
    }

    #[test]
    fn parse_overflow() {
        assert_eq!(
            Money::parse("92233720368547758.08"),
            Err(MoneyError::Overflow)
        );
        assert_eq!(
            Money::parse("-92233720368547758.09"),
            Err(MoneyError::Overflow)
        );
        assert_eq!(
            Money::parse(&"9".repeat(100)),
            Err(MoneyError::Overflow)
        );
        // Invalid wins over overflow.
        assert_eq!(
            Money::parse(&format!("{}x", "9".repeat(100))),
            Err(MoneyError::Invalid)
        );
    }

    #[test]
    fn add_sub() {
        assert_eq!(m(1).checked_add(m(2)), Some(m(3)));
        assert_eq!(m(i64::MAX).checked_add(m(1)), None);
        assert_eq!(m(i64::MIN).checked_sub(m(1)), None);
        assert_eq!(m(5).checked_sub(m(7)), Some(m(-2)));
    }

    #[test]
    fn rates() {
        assert_eq!(m(1000).apply_rate(2_500), Some(m(250)));
        assert_eq!(m(1).apply_rate(5_000), Some(m(1))); // 0.5 -> 1
        assert_eq!(m(-1).apply_rate(5_000), Some(m(-1))); // -0.5 -> -1
        assert_eq!(m(1).apply_rate(4_999), Some(m(0)));
        assert_eq!(m(-1).apply_rate(-5_000), Some(m(1)));
        assert_eq!(m(i64::MAX).apply_rate(10_000), Some(m(i64::MAX)));
        assert_eq!(m(i64::MAX).apply_rate(20_000), None);
        assert_eq!(m(i64::MIN).apply_rate(-10_000), None);
    }

    #[test]
    fn splits() {
        assert_eq!(m(100).split(0), vec![]);
        assert_eq!(m(100).split(3), vec![m(34), m(33), m(33)]);
        assert_eq!(m(-100).split(3), vec![m(-34), m(-33), m(-33)]);
        assert_eq!(m(2).split(4), vec![m(1), m(1), m(0), m(0)]);
        assert_eq!(m(-2).split(4), vec![m(-1), m(-1), m(0), m(0)]);
        let parts = m(i64::MIN).split(7);
        assert_eq!(parts.iter().map(|p| p.cents() as i128).sum::<i128>(), i64::MIN as i128);
    }
}
```

A few implementation choices worth knowing about:

- **`parse`** checks the syntax of the whole string before computing anything. Malformed text always gives `Invalid`, even if it is also very long. The value is accumulated in `i128` with checked arithmetic, so `-92233720368547758.08` (exactly `i64::MIN` cents) is accepted.
- **`Display`** uses `unsigned_abs`, so `i64::MIN` formats correctly.
- **`apply_rate`** does the multiplication in `i128`, which cannot overflow for any pair of `i64` values. It rounds, then range-checks the result.
- **`split`** uses truncating division. The first `|remainder|` parts each get one more cent away from zero, so this works for negative amounts and for `i64::MIN`.

I haven't compiled or run this here. Running `cargo test` will run the included tests.