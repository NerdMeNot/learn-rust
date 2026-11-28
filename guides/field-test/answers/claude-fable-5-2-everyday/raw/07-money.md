```rust
//! A small money type stored as a whole number of cents in an `i64`.

use std::fmt;
use std::str::FromStr;

/// An amount of money, stored as a whole number of cents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money {
    cents: i64,
}

/// Errors produced when parsing a [`Money`] value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoneyError {
    /// The input is not a well-formed amount.
    Invalid,
    /// The input is well-formed but does not fit in an `i64` number of cents.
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

impl Money {
    /// Creates an amount from a whole number of cents.
    pub fn from_cents(cents: i64) -> Money {
        Money { cents }
    }

    /// Returns the amount as a whole number of cents.
    pub fn cents(self) -> i64 {
        self.cents
    }

    /// Parses a decimal amount such as `"12.34"`, `"-0.05"`, `"7"` or `"7.5"`.
    ///
    /// Accepted format: an optional sign (`-` or `+`), one or more ASCII
    /// digits, and optionally a `.` followed by one or two ASCII digits
    /// (`"7.5"` means 7.50). Everything else is [`MoneyError::Invalid`],
    /// including empty input, surrounding whitespace, a missing whole part
    /// (`".50"`), a trailing dot (`"12."`), more than two fractional digits,
    /// and thousands separators.
    ///
    /// Well-formed input that does not fit in an `i64` number of cents is
    /// [`MoneyError::Overflow`].
    pub fn parse(s: &str) -> Result<Money, MoneyError> {
        let (negative, body) = match s.as_bytes().first() {
            Some(b'-') => (true, &s[1..]),
            Some(b'+') => (false, &s[1..]),
            _ => (false, s),
        };

        let (whole, frac) = match body.split_once('.') {
            Some((whole, frac)) => (whole, Some(frac)),
            None => (body, None),
        };

        // Validate the whole shape first so that malformed input is always
        // reported as Invalid, never as Overflow.
        if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
            return Err(MoneyError::Invalid);
        }
        if let Some(frac) = frac {
            if frac.is_empty() || frac.len() > 2 || !frac.bytes().all(|b| b.is_ascii_digit()) {
                return Err(MoneyError::Invalid);
            }
        }

        // Accumulate as a negative number: the negative range of i64 is one
        // larger than the positive range, so this lets i64::MIN parse.
        let mut acc: i64 = 0;
        for b in whole.bytes() {
            acc = acc
                .checked_mul(10)
                .and_then(|v| v.checked_sub(i64::from(b - b'0')))
                .ok_or(MoneyError::Overflow)?;
        }

        let frac_cents = match frac.map(str::as_bytes) {
            None => 0,
            Some(digits) => {
                let tens = i64::from(digits[0] - b'0');
                let ones = digits.get(1).map_or(0, |d| i64::from(d - b'0'));
                tens * 10 + ones
            }
        };

        acc = acc
            .checked_mul(100)
            .and_then(|v| v.checked_sub(frac_cents))
            .ok_or(MoneyError::Overflow)?;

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

    /// Multiplies the amount by a rate given in basis points
    /// (1 basis point = 0.01%, so 10 000 basis points = 100%).
    ///
    /// The result is rounded to the nearest cent, with exact halves rounded
    /// away from zero (0.5 cents becomes 1 cent, -0.5 cents becomes -1 cent).
    /// Negative rates are allowed. Returns `None` if the result does not fit
    /// in an `i64` number of cents.
    pub fn apply_rate(self, basis_points: i64) -> Option<Money> {
        const SCALE: i128 = 10_000;

        // The product of two i64 values always fits in an i128.
        let product = i128::from(self.cents) * i128::from(basis_points);
        let mut quotient = product / SCALE;
        let remainder = product % SCALE;
        if remainder.abs() * 2 >= SCALE {
            quotient += product.signum();
        }
        i64::try_from(quotient).ok().map(Money::from_cents)
    }

    /// Splits the amount into `parts` amounts that sum exactly to `self`.
    ///
    /// The parts are as equal as possible: they differ by at most one cent,
    /// and the leftover cents go to the first parts. For example, 1.00 split
    /// three ways is `[0.34, 0.33, 0.33]`, and -1.00 is `[-0.34, -0.33, -0.33]`.
    ///
    /// Returns an empty vector when `parts` is zero.
    pub fn split(self, parts: usize) -> Vec<Money> {
        if parts == 0 {
            return Vec::new();
        }

        // Work in i128 so that neither `parts` nor the division can overflow.
        let total = i128::from(self.cents);
        let n = parts as i128;
        let base = (total / n) as i64;
        let remainder = total % n;

        // |remainder| < parts, so it fits in usize. When the remainder is
        // non-zero, parts >= 2 and |base| <= 2^62, so `base + step` cannot
        // overflow.
        let extra = remainder.unsigned_abs() as usize;
        let step = remainder.signum() as i64;

        (0..parts)
            .map(|i| Money::from_cents(if i < extra { base + step } else { base }))
            .collect()
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // unsigned_abs avoids overflow for i64::MIN.
        let abs = self.cents.unsigned_abs();
        let sign = if self.cents < 0 { "-" } else { "" };
        let text = format!("{sign}{}.{:02}", abs / 100, abs % 100);
        // `pad` honours width, fill and alignment, e.g. `{:>10}`.
        f.pad(&text)
    }
}

impl FromStr for Money {
    type Err = MoneyError;

    fn from_str(s: &str) -> Result<Money, MoneyError> {
        Money::parse(s)
    }
}
```

I have not compiled or tested this. The spec left a few behaviours open, so these are the choices I made:

- **Parsing is strict:** it takes an optional `-` or `+`, at least one digit, and optionally a `.` with one or two digits (`"7.5"` is 7.50). Whitespace, `".50"`, `"12."` and three or more decimals are `Invalid`; a well-formed but too-large value is `Overflow`.
- **`apply_rate` rounds half away from zero:** the result goes to the nearest cent, and it returns `None` only if the result doesn't fit in an `i64`. If you need banker's rounding instead, that is a small change to the rounding step.
- **`split` gives leftover cents to the first parts:** the parts always sum to the original and differ by at most one cent. `split(0)` returns an empty vector rather than panicking.
- **`FromStr` is an addition:** I implemented it so `"12.34".parse::<Money>()` works; it just delegates to `Money::parse`.