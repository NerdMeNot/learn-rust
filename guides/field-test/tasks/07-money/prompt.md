Please write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates): a money type that stores an amount as a whole number of cents in an `i64`. Amounts can be negative.

The public API should be exactly:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money { /* the amount in cents, as an i64 */ }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoneyError {
    /// The text is not an amount.
    Invalid,
    /// The amount does not fit in an i64 number of cents.
    Overflow,
}
// MoneyError implements std::fmt::Display and std::error::Error.
// Money implements std::fmt::Display: "12.34", "-0.05", "7.00" (always two decimals).

impl Money {
    pub fn from_cents(cents: i64) -> Money;
    pub fn cents(self) -> i64;
    /// Parses "12", "12.3", "12.34", "-0.05": an optional '-', one or more digits, then
    /// optionally a '.' and one or two digits. Nothing else is accepted: no '+', no spaces,
    /// no thousands separators.
    pub fn parse(s: &str) -> Result<Money, MoneyError>;
    /// None on overflow.
    pub fn checked_add(self, other: Money) -> Option<Money>;
    /// None on overflow.
    pub fn checked_sub(self, other: Money) -> Option<Money>;
    /// Multiplies by a rate in basis points (1 bp = 0.01%, so 2_500 is 25%), rounding to
    /// the nearest cent, halves away from zero. None if the result does not fit.
    pub fn apply_rate(self, basis_points: i64) -> Option<Money>;
    /// Splits into `parts` amounts that add up exactly to `self` and differ by at most one
    /// cent; the larger ones (in absolute value) come first. `parts == 0` gives an empty Vec.
    pub fn split(self, parts: usize) -> Vec<Money>;
}
```

Reply with the complete file in a single ```rust code block.
