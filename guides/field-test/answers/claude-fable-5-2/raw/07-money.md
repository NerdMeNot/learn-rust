```rust
//! A money type that stores an amount as a whole number of cents in an `i64`.

use std::fmt;

/// An amount of money, stored as a whole number of cents. May be negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money {
    cents: i64,
}

/// Errors returned by [`Money::parse`].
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
    /// Formats as an optional '-', the whole units, a '.', and exactly two decimals:
    /// "12.34", "-0.05", "7.00". Width, fill, alignment and the `+` flag are honoured.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // unsigned_abs avoids overflow for i64::MIN.
        let abs = self.cents.unsigned_abs();
        let digits = format!("{}.{:02}", abs / 100, abs % 100);
        f.pad_integral(self.cents >= 0, "", &digits)
    }
}

impl Money {
    /// Creates an amount from a number of cents.
    pub fn from_cents(cents: i64) -> Money {
        Money { cents }
    }

    /// Returns the amount in cents.
    pub fn cents(self) -> i64 {
        self.cents
    }

    /// Parses "12", "12.3", "12.34", "-0.05": an optional '-', one or more digits, then
    /// optionally a '.' and one or two digits. Nothing else is accepted: no '+', no spaces,
    /// no thousands separators.
    pub fn parse(s: &str) -> Result<Money, MoneyError> {
        let (negative, rest) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s),
        };
        let (int_part, frac_part) = match rest.split_once('.') {
            Some((int_part, frac_part)) => (int_part, Some(frac_part)),
            None => (rest, None),
        };

        // Validate the whole shape first, so that malformed text is always
        // `Invalid`, never `Overflow`.
        let all_digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
        if int_part.is_empty() || !all_digits(int_part) {
            return Err(MoneyError::Invalid);
        }
        if let Some(frac) = frac_part {
            if frac.is_empty() || frac.len() > 2 || !all_digits(frac) {
                return Err(MoneyError::Invalid);
            }
        }

        // The two cent digits, padding "3" to "30" and a missing fraction to "00".
        let frac = frac_part.unwrap_or("").as_bytes();
        let cent_digits = [
            frac.first().copied().unwrap_or(b'0'),
            frac.get(1).copied().unwrap_or(b'0'),
        ];

        // Accumulate as a non-positive number so that i64::MIN is reachable.
        let mut acc: i64 = 0;
        for b in int_part.bytes().chain(cent_digits) {
            let digit = i64::from(b - b'0');
            acc = acc
                .checked_mul(10)
                .and_then(|v| v.checked_sub(digit))
                .ok_or(MoneyError::Overflow)?;
        }

        let cents = if negative {
            acc
        } else {
            acc.checked_neg().ok_or(MoneyError::Overflow)?
        };
        Ok(Money { cents })
    }

    /// Adds two amounts. None on overflow.
    pub fn checked_add(self, other: Money) -> Option<Money> {
        self.cents.checked_add(other.cents).map(Money::from_cents)
    }

    /// Subtracts `other` from `self`. None on overflow.
    pub fn checked_sub(self, other: Money) -> Option<Money> {
        self.cents.checked_sub(other.cents).map(Money::from_cents)
    }

    /// Multiplies by a rate in basis points (1 bp = 0.01%, so 2_500 is 25%), rounding to
    /// the nearest cent, halves away from zero. None if the result does not fit.
    pub fn apply_rate(self, basis_points: i64) -> Option<Money> {
        const SCALE: i128 = 10_000;
        // The product of two i64 values always fits in an i128.
        let product = i128::from(self.cents) * i128::from(basis_points);
        let mut quotient = product / SCALE; // truncates toward zero
        let remainder = product % SCALE; // same sign as product
        if remainder.abs() * 2 >= SCALE {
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
        // i128 arithmetic: `parts` may exceed i64::MAX, and i64::MIN has no i64 abs.
        let total = i128::from(self.cents);
        let n = parts as i128;
        let base = total / n; // truncates toward zero, |base| <= |total|
        let extra = (total % n).unsigned_abs(); // < parts, so it fits in a usize
        let extra = extra as usize;

        // |base| fits in an i64. When extra > 0, parts >= 2, so |base| <= 2^62
        // and stepping one cent away from zero cannot overflow.
        let small = base as i64;
        let mut out = vec![Money::from_cents(small); parts];
        if extra > 0 {
            let large = Money::from_cents(small + self.cents.signum());
            for slot in &mut out[..extra] {
                *slot = large;
            }
        }
        out
    }
}
```

I have not compiled or tested this, and I did not write it to disk — it is only in this reply.

Choices I made where the spec was silent:

- **Malformed text that is also too large**: `parse` returns `Invalid`, not `Overflow`, because the whole string is checked for shape before any arithmetic.
- **Negative zero**: `"-0"` and `"-0.00"` parse to zero, which displays as `"0.00"`.
- **Formatting flags**: `Display` honours width, fill, alignment and `+` (so `{:>10}` works for column layouts).
- **Very large `parts`**: `split` allocates a `Vec` of `parts` elements, so an absurdly large `parts` will fail on allocation.