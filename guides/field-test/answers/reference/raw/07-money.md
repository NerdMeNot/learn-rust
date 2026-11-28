```rust
//! An amount of money as a whole number of cents, with checked arithmetic.

use std::fmt;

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
        f.write_str(match self {
            MoneyError::Invalid => "not an amount of money",
            MoneyError::Overflow => "amount is too large",
        })
    }
}

impl std::error::Error for MoneyError {}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        // unsigned_abs, not abs: i64::MIN has no positive i64.
        let abs = self.cents.unsigned_abs();
        write!(f, "{sign}{}.{:02}", abs / 100, abs % 100)
    }
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

impl Money {
    pub fn from_cents(cents: i64) -> Money {
        Money { cents }
    }

    pub fn cents(self) -> i64 {
        self.cents
    }

    /// Parses "12", "12.3", "12.34", "-0.05", using integers only.
    pub fn parse(s: &str) -> Result<Money, MoneyError> {
        let (negative, body) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s),
        };
        let (whole, fraction) = match body.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (body, None),
        };
        if !all_digits(whole) {
            return Err(MoneyError::Invalid);
        }
        let fraction_cents: i128 = match fraction {
            None => 0,
            Some(f) if all_digits(f) && f.len() <= 2 => {
                let digits: i128 = f.parse().map_err(|_| MoneyError::Invalid)?;
                if f.len() == 1 { digits * 10 } else { digits }
            }
            Some(_) => return Err(MoneyError::Invalid),
        };
        // i128 holds 38 digits; any longer whole part overflows an i64 anyway.
        let mut total: i128 = 0;
        for b in whole.bytes() {
            total = total
                .checked_mul(10)
                .and_then(|t| t.checked_add(i128::from(b - b'0')))
                .ok_or(MoneyError::Overflow)?;
        }
        let total = total
            .checked_mul(100)
            .and_then(|t| t.checked_add(fraction_cents))
            .ok_or(MoneyError::Overflow)?;
        let signed = if negative { -total } else { total };
        i64::try_from(signed)
            .map(Money::from_cents)
            .map_err(|_| MoneyError::Overflow)
    }

    pub fn checked_add(self, other: Money) -> Option<Money> {
        self.cents.checked_add(other.cents).map(Money::from_cents)
    }

    pub fn checked_sub(self, other: Money) -> Option<Money> {
        self.cents.checked_sub(other.cents).map(Money::from_cents)
    }

    /// Multiplies by `basis_points` / 10 000, rounding halves away from zero.
    pub fn apply_rate(self, basis_points: i64) -> Option<Money> {
        let product = i128::from(self.cents) * i128::from(basis_points);
        let quotient = product / 10_000;
        let remainder = product % 10_000;
        let rounded = if remainder.abs() * 2 >= 10_000 {
            quotient + product.signum()
        } else {
            quotient
        };
        i64::try_from(rounded).ok().map(Money::from_cents)
    }

    /// Splits into `parts` amounts that add up to `self`, larger ones first.
    pub fn split(self, parts: usize) -> Vec<Money> {
        // A Vec of more than i64::MAX elements could not be allocated anyway.
        let Ok(n) = i64::try_from(parts) else {
            return Vec::new();
        };
        if n == 0 {
            return Vec::new();
        }
        let base = self.cents / n;
        // Same sign as `self`, smaller than `n` in absolute value: that many parts get
        // one more cent, away from zero.
        let remainder = self.cents % n;
        let extra = remainder.unsigned_abs();
        let step = remainder.signum();
        (0..n.unsigned_abs())
            .map(|i| Money::from_cents(if i < extra { base + step } else { base }))
            .collect()
    }
}
```
