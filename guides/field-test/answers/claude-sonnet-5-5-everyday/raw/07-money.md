```rust
//! A fixed-point money type stored as a whole number of cents in an `i64`.
//!
//! Semantics:
//! - [`Money::parse`] accepts an optional leading `-`, one or more ASCII digits,
//!   and optionally a `.` followed by one or two digits (`"12"`, `"12.3"`,
//!   `"-0.05"`). Anything else (whitespace, `+`, `"12."`, `".5"`, three or more
//!   decimals, thousands separators) is [`MoneyError::Invalid`]. Well-formed
//!   input that doesn't fit in an `i64` of cents is [`MoneyError::Overflow`].
//! - `Display` always prints at least one integer digit and exactly two
//!   decimals, with a leading `-` for negative amounts (`"-0.05"`).
//! - [`Money::apply_rate`] returns `amount * basis_points / 10_000`, rounded to
//!   the nearest cent with ties rounded away from zero.
//! - [`Money::split`] divides an amount into parts whose sum is exactly the
//!   original. Parts differ by at most one cent, and the earlier parts hold
//!   the extra cents.

use std::error::Error;
use std::fmt;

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

impl Error for MoneyError {}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        // `unsigned_abs` handles `i64::MIN` without overflow.
        let abs = self.cents.unsigned_abs();
        let text = format!("{sign}{}.{:02}", abs / 100, abs % 100);
        // `pad` honours width/alignment flags such as `{:>10}`.
        f.pad(&text)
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

    /// Parses an amount such as `"12"`, `"12.3"`, `"12.34"` or `"-0.05"`.
    pub fn parse(s: &str) -> Result<Money, MoneyError> {
        let (negative, body) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s),
        };

        let (int_part, frac_part) = match body.split_once('.') {
            Some((int_part, frac_part)) => (int_part, Some(frac_part)),
            None => (body, None),
        };

        // Validate the full syntax first, so malformed input is always
        // `Invalid` rather than `Overflow`.
        if int_part.is_empty() || !all_ascii_digits(int_part) {
            return Err(MoneyError::Invalid);
        }
        let frac_cents: u128 = match frac_part {
            None => 0,
            Some(frac) => {
                if frac.is_empty() || frac.len() > 2 || !all_ascii_digits(frac) {
                    return Err(MoneyError::Invalid);
                }
                let value = digits_value(frac).ok_or(MoneyError::Overflow)?;
                if frac.len() == 1 { value * 10 } else { value }
            }
        };

        let whole = digits_value(int_part).ok_or(MoneyError::Overflow)?;
        let magnitude = whole
            .checked_mul(100)
            .and_then(|m| m.checked_add(frac_cents))
            .ok_or(MoneyError::Overflow)?;

        // The magnitude of `i64::MIN` is 2^63, so anything larger cannot fit
        // regardless of sign. This bound also makes the `i128` cast lossless.
        if magnitude > u128::from(i64::MIN.unsigned_abs()) {
            return Err(MoneyError::Overflow);
        }
        let signed = if negative {
            -(magnitude as i128)
        } else {
            magnitude as i128
        };
        i64::try_from(signed)
            .map(Money::from_cents)
            .map_err(|_| MoneyError::Overflow)
    }

    /// Adds two amounts, returning `None` on overflow.
    pub fn checked_add(self, other: Money) -> Option<Money> {
        self.cents.checked_add(other.cents).map(Money::from_cents)
    }

    /// Subtracts `other` from `self`, returning `None` on overflow.
    pub fn checked_sub(self, other: Money) -> Option<Money> {
        self.cents.checked_sub(other.cents).map(Money::from_cents)
    }

    /// Returns this amount multiplied by a rate given in basis points
    /// (1 bp = 0.01%, so 10_000 bp = 100%), rounded to the nearest cent with
    /// ties rounded away from zero. Negative rates are allowed.
    ///
    /// Returns `None` if the result does not fit in an `i64` of cents.
    pub fn apply_rate(self, basis_points: i64) -> Option<Money> {
        // An i64 * i64 product always fits in an i128.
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

    /// Splits the amount into `parts` amounts that sum exactly to the original.
    ///
    /// Each part is within one cent of every other part. Leftover cents go to
    /// the earliest parts (for negative amounts, the earliest parts get one
    /// extra negative cent). Returns an empty `Vec` when `parts` is zero.
    pub fn split(self, parts: usize) -> Vec<Money> {
        if parts == 0 {
            return Vec::new();
        }
        // usize is at most 64 bits on all supported targets, so this is lossless.
        let n = parts as i128;
        let total = i128::from(self.cents);
        let base = total / n;
        let remainder = total % n; // same sign as `total`, |remainder| < n
        let extra_parts = remainder.unsigned_abs();
        let step = remainder.signum();

        (0..parts)
            .map(|i| {
                let cents = if (i as u128) < extra_parts {
                    base + step
                } else {
                    base
                };
                // When there is a remainder, |base| + 1 <= |total|, so every
                // part fits in an i64.
                let cents = i64::try_from(cents)
                    .expect("a part never exceeds the magnitude of the whole");
                Money::from_cents(cents)
            })
            .collect()
    }
}

fn all_ascii_digits(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit())
}

/// Parses a string of ASCII digits (already validated) into a `u128`.
/// Returns `None` if the value overflows `u128`.
fn digits_value(s: &str) -> Option<u128> {
    s.bytes().try_fold(0u128, |acc, b| {
        acc.checked_mul(10)?.checked_add(u128::from(b - b'0'))
    })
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
        assert_eq!(m(5).to_string(), "0.05");
        assert_eq!(m(-5).to_string(), "-0.05");
        assert_eq!(m(-1234).to_string(), "-12.34");
        assert_eq!(m(0).to_string(), "0.00");
        assert_eq!(m(i64::MAX).to_string(), "92233720368547758.07");
        assert_eq!(m(i64::MIN).to_string(), "-92233720368547758.08");
        assert_eq!(format!("{:>8}", m(150)), "    1.50");
    }

    #[test]
    fn parse_valid() {
        assert_eq!(Money::parse("12.34"), Ok(m(1234)));
        assert_eq!(Money::parse("12.3"), Ok(m(1230)));
        assert_eq!(Money::parse("12"), Ok(m(1200)));
        assert_eq!(Money::parse("0.05"), Ok(m(5)));
        assert_eq!(Money::parse("-0.05"), Ok(m(-5)));
        assert_eq!(Money::parse("-0"), Ok(m(0)));
        assert_eq!(Money::parse("007.50"), Ok(m(750)));
        assert_eq!(Money::parse("92233720368547758.07"), Ok(m(i64::MAX)));
        assert_eq!(Money::parse("-92233720368547758.08"), Ok(m(i64::MIN)));
    }

    #[test]
    fn parse_invalid() {
        for s in [
            "", "-", ".", "12.", ".5", "1.234", "+1", " 1", "1 ", "1,000", "--1", "1.2.3",
            "1e3", "abc", "-.5", "1.-5", "１",
        ] {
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
            Money::parse("-92233720368547758.09"),
            Err(MoneyError::Overflow)
        );
        let huge = "9".repeat(100);
        assert_eq!(Money::parse(&huge), Err(MoneyError::Overflow));
        // Malformed input is Invalid even if the digits would overflow.
        assert_eq!(Money::parse(&format!("{huge}x")), Err(MoneyError::Invalid));
    }

    #[test]
    fn display_parse_round_trip() {
        for c in [0, 1, -1, 99, -99, 100, 123_456, i64::MAX, i64::MIN] {
            assert_eq!(Money::parse(&m(c).to_string()), Ok(m(c)));
        }
    }

    #[test]
    fn checked_arithmetic() {
        assert_eq!(m(100).checked_add(m(250)), Some(m(350)));
        assert_eq!(m(100).checked_sub(m(250)), Some(m(-150)));
        assert_eq!(m(i64::MAX).checked_add(m(1)), None);
        assert_eq!(m(i64::MIN).checked_sub(m(1)), None);
    }

    #[test]
    fn apply_rate() {
        assert_eq!(m(10_000).apply_rate(250), Some(m(250))); // 2.5% of 100.00
        assert_eq!(m(1234).apply_rate(10_000), Some(m(1234))); // 100%
        assert_eq!(m(1234).apply_rate(0), Some(m(0)));
        assert_eq!(m(1).apply_rate(5_000), Some(m(1))); // 0.5 rounds away from zero
        assert_eq!(m(-1).apply_rate(5_000), Some(m(-1)));
        assert_eq!(m(1).apply_rate(4_999), Some(m(0)));
        assert_eq!(m(1000).apply_rate(-1_000), Some(m(-100)));
        assert_eq!(m(i64::MAX).apply_rate(20_000), None);
        assert_eq!(m(i64::MIN).apply_rate(10_000), Some(m(i64::MIN)));
        assert_eq!(m(i64::MIN).apply_rate(-10_000), None);
    }

    #[test]
    fn split() {
        assert_eq!(m(100).split(3), vec![m(34), m(33), m(33)]);
        assert_eq!(m(-100).split(3), vec![m(-34), m(-33), m(-33)]);
        assert_eq!(m(2).split(4), vec![m(1), m(1), m(0), m(0)]);
        assert_eq!(m(100).split(1), vec![m(100)]);
        assert_eq!(m(100).split(0), Vec::<Money>::new());

        for (c, n) in [(i64::MAX, 7), (i64::MIN, 7), (i64::MIN, 1), (-7, 10), (12_345, 13)] {
            let parts = m(c).split(n);
            assert_eq!(parts.len(), n);
            let sum: i128 = parts.iter().map(|p| i128::from(p.cents())).sum();
            assert_eq!(sum, i128::from(c));
            let max = parts.iter().map(|p| p.cents()).max().unwrap();
            let min = parts.iter().map(|p| p.cents()).min().unwrap();
            assert!(max - min <= 1);
        }
    }

    #[test]
    fn error_display() {
        assert_eq!(MoneyError::Invalid.to_string(), "invalid money amount");
        assert_eq!(MoneyError::Overflow.to_string(), "money amount out of range");
    }
}
```

The spec left a few behaviors open, so I picked these (they're also in the module docs):

- **`parse` is strict.** It accepts an optional `-`, digits, and up to two decimals. It doesn't round extra decimals, and it rejects `+`, whitespace, and `"12."`.
- **`apply_rate` returns the amount at that rate** (`amount × bp / 10_000`), not `amount × (1 + rate)`. It rounds half away from zero. If you want banker's rounding, change the `rounded` expression.
- **`split(0)` returns an empty `Vec`** instead of panicking. Extra cents go to the first parts.

I haven't compiled or run this; it's just the file as written.