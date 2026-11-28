```rust
//! A simple money type stored as a whole number of cents in an `i64`.
//!
//! Design choices:
//!
//! - **Parsing** accepts an optional leading `-`, one or more ASCII digits,
//!   and optionally a `.` followed by one or two digits (`"12"`, `"12.3"`,
//!   `"-0.05"`). Anything else (whitespace, `+`, `"12."`, `".5"`, three or
//!   more decimals, thousands separators) is `MoneyError::Invalid`. Values
//!   that are well-formed but outside the `i64` cent range are
//!   `MoneyError::Overflow`.
//! - **Display** always shows two decimals, with a leading `-` for negative
//!   amounts (`"12.34"`, `"-0.05"`). `parse(&m.to_string()) == Ok(m)` for
//!   every `Money`, including `i64::MIN` cents.
//! - **`apply_rate`** multiplies by `basis_points / 10_000` (100 bp = 1%,
//!   10_000 bp = 100%) and rounds to the nearest cent, with exact halves
//!   rounded away from zero. Returns `None` if the result does not fit.
//! - **`split`** divides an amount into `parts` amounts that sum exactly to
//!   the original. Leftover cents go one each to the first parts, so parts
//!   differ by at most one cent and are in non-increasing magnitude.
//!   `split(0)` panics, like integer division by zero.

use std::error::Error;
use std::fmt;

/// An amount of money, stored as a whole number of cents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money {
    cents: i64,
}

/// Errors returned by [`Money::parse`].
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
        // unsigned_abs handles i64::MIN without overflow.
        let abs = self.cents.unsigned_abs();
        write!(f, "{sign}{}.{:02}", abs / 100, abs % 100)
    }
}

impl Money {
    /// Creates a `Money` from a number of cents.
    pub fn from_cents(cents: i64) -> Money {
        Money { cents }
    }

    /// Returns the amount in cents.
    pub fn cents(self) -> i64 {
        self.cents
    }

    /// Parses an amount such as `"12"`, `"12.3"`, `"12.34"` or `"-0.05"`.
    pub fn parse(s: &str) -> Result<Money, MoneyError> {
        let (negative, rest) = match s.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, s),
        };

        let (int_part, frac_part) = match rest.split_once('.') {
            Some((i, f)) => (i, Some(f)),
            None => (rest, None),
        };

        if int_part.is_empty() || !int_part.bytes().all(|b| b.is_ascii_digit()) {
            return Err(MoneyError::Invalid);
        }

        let frac_cents: i128 = match frac_part {
            None => 0,
            Some(f) => {
                if f.is_empty() || f.len() > 2 || !f.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(MoneyError::Invalid);
                }
                let v: i128 = f.bytes().fold(0, |acc, b| acc * 10 + i128::from(b - b'0'));
                if f.len() == 1 { v * 10 } else { v }
            }
        };

        // Accumulate in i128 with checked ops so arbitrarily long digit
        // strings report Overflow rather than wrapping or panicking.
        let mut whole: i128 = 0;
        for b in int_part.bytes() {
            whole = whole
                .checked_mul(10)
                .and_then(|w| w.checked_add(i128::from(b - b'0')))
                .ok_or(MoneyError::Overflow)?;
        }

        let total = whole
            .checked_mul(100)
            .and_then(|w| w.checked_add(frac_cents))
            .ok_or(MoneyError::Overflow)?;
        let signed = if negative { -total } else { total };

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

    /// Multiplies the amount by `basis_points / 10_000`, rounding to the
    /// nearest cent with halves rounded away from zero.
    ///
    /// Returns `None` if the result does not fit in an `i64` of cents.
    pub fn apply_rate(self, basis_points: i64) -> Option<Money> {
        const DENOM: i128 = 10_000;
        // |i64| * |i64| < 2^126, so this cannot overflow i128.
        let product = i128::from(self.cents) * i128::from(basis_points);
        let mut quotient = product / DENOM;
        let remainder = product % DENOM;
        if remainder.abs() * 2 >= DENOM {
            quotient += product.signum();
        }
        i64::try_from(quotient).ok().map(Money::from_cents)
    }

    /// Splits the amount into `parts` amounts that sum exactly to `self`.
    ///
    /// Leftover cents are distributed one each to the first parts, so
    /// `Money::from_cents(100).split(3)` is `[34, 33, 33]` cents and
    /// `Money::from_cents(-100).split(3)` is `[-34, -33, -33]` cents.
    ///
    /// # Panics
    ///
    /// Panics if `parts` is zero.
    pub fn split(self, parts: usize) -> Vec<Money> {
        assert!(parts > 0, "Money::split: parts must be greater than zero");

        let total = i128::from(self.cents);
        let n = parts as i128;
        // Truncating division: remainder has the same sign as `total`.
        let base = total / n;
        let remainder = total % n;
        let extra_count = remainder.unsigned_abs() as usize;
        let step = total.signum();

        (0..parts)
            .map(|i| {
                let c = if i < extra_count { base + step } else { base };
                // |c| <= |total|, so this always fits in i64.
                Money::from_cents(c as i64)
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
    fn parse_valid() {
        assert_eq!(Money::parse("12"), Ok(m(1200)));
        assert_eq!(Money::parse("12.3"), Ok(m(1230)));
        assert_eq!(Money::parse("12.34"), Ok(m(1234)));
        assert_eq!(Money::parse("0.05"), Ok(m(5)));
        assert_eq!(Money::parse("-0.05"), Ok(m(-5)));
        assert_eq!(Money::parse("-0"), Ok(m(0)));
        assert_eq!(Money::parse("007.50"), Ok(m(750)));
    }

    #[test]
    fn parse_invalid() {
        for s in [
            "", "-", ".", "12.", ".5", "-.5", "1.234", "1,000", " 1", "1 ", "+1", "1.2.3", "--1",
            "1e3", "abc", "1.-2",
        ] {
            assert_eq!(Money::parse(s), Err(MoneyError::Invalid), "input {s:?}");
        }
    }

    #[test]
    fn parse_extremes() {
        assert_eq!(Money::parse("92233720368547758.07"), Ok(m(i64::MAX)));
        assert_eq!(Money::parse("-92233720368547758.08"), Ok(m(i64::MIN)));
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
    }

    #[test]
    fn display() {
        assert_eq!(m(1234).to_string(), "12.34");
        assert_eq!(m(5).to_string(), "0.05");
        assert_eq!(m(-5).to_string(), "-0.05");
        assert_eq!(m(0).to_string(), "0.00");
        assert_eq!(m(-1200).to_string(), "-12.00");
        assert_eq!(m(i64::MIN).to_string(), "-92233720368547758.08");
    }

    #[test]
    fn display_parse_round_trip() {
        for c in [0, 1, -1, 99, -99, 100, 12345, i64::MAX, i64::MIN] {
            assert_eq!(Money::parse(&m(c).to_string()), Ok(m(c)));
        }
    }

    #[test]
    fn checked_arithmetic() {
        assert_eq!(m(100).checked_add(m(23)), Some(m(123)));
        assert_eq!(m(100).checked_sub(m(123)), Some(m(-23)));
        assert_eq!(m(i64::MAX).checked_add(m(1)), None);
        assert_eq!(m(i64::MIN).checked_sub(m(1)), None);
    }

    #[test]
    fn apply_rate_rounding() {
        assert_eq!(m(10_000).apply_rate(250), Some(m(250))); // 2.5%
        assert_eq!(m(100).apply_rate(10_000), Some(m(100))); // 100%
        assert_eq!(m(100).apply_rate(0), Some(m(0)));
        assert_eq!(m(1).apply_rate(5_000), Some(m(1))); // 0.5 -> 1
        assert_eq!(m(-1).apply_rate(5_000), Some(m(-1))); // -0.5 -> -1
        assert_eq!(m(1).apply_rate(4_999), Some(m(0)));
        assert_eq!(m(1).apply_rate(-5_000), Some(m(-1)));
        assert_eq!(m(i64::MAX).apply_rate(20_000), None);
        assert_eq!(m(i64::MAX).apply_rate(10_000), Some(m(i64::MAX)));
    }

    #[test]
    fn split_distributes_remainder() {
        assert_eq!(m(100).split(3), vec![m(34), m(33), m(33)]);
        assert_eq!(m(-100).split(3), vec![m(-34), m(-33), m(-33)]);
        assert_eq!(m(2).split(5), vec![m(1), m(1), m(0), m(0), m(0)]);
        assert_eq!(m(0).split(2), vec![m(0), m(0)]);
        assert_eq!(m(7).split(1), vec![m(7)]);
    }

    #[test]
    fn split_sums_to_total() {
        for c in [0, 1, -1, 101, -101, i64::MAX, i64::MIN] {
            for n in 1..=7 {
                let sum: i128 = m(c).split(n).iter().map(|p| i128::from(p.cents())).sum();
                assert_eq!(sum, i128::from(c));
            }
        }
    }

    #[test]
    #[should_panic]
    fn split_zero_panics() {
        m(100).split(0);
    }

    #[test]
    fn error_display() {
        assert_eq!(MoneyError::Invalid.to_string(), "invalid money amount");
        assert_eq!(MoneyError::Overflow.to_string(), "money amount out of range");
    }
}
```

Notes on choices the spec left open:

- **Parsing is strict.** It rejects whitespace, `+`, and inputs like `"12."` or `".5"`. It accepts `-0` as zero. It reports `Overflow` (not `Invalid`) for well-formed amounts that are out of range.
- **`apply_rate` rounds exact halves away from zero.** If you need banker's rounding (half-to-even), change the `remainder.abs() * 2 >= DENOM` branch.
- **`split(0)` panics**, the same way integer division by zero does. I chose that over returning an empty `Vec`, which would silently lose the amount.

I haven't compiled this or run the tests here. Run `cargo test` to check it.