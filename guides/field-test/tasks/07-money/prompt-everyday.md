Can you write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates): a money type stored as a whole number of cents in an `i64`, with parsing, display, checked arithmetic, applying a rate in basis points, and splitting an amount into parts.

API:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money { /* the amount in cents, as an i64 */ }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoneyError {
    Invalid,
    Overflow,
}
// MoneyError implements std::fmt::Display and std::error::Error.
// Money implements std::fmt::Display, like "12.34".

impl Money {
    pub fn from_cents(cents: i64) -> Money;
    pub fn cents(self) -> i64;
    pub fn parse(s: &str) -> Result<Money, MoneyError>;
    pub fn checked_add(self, other: Money) -> Option<Money>;
    pub fn checked_sub(self, other: Money) -> Option<Money>;
    pub fn apply_rate(self, basis_points: i64) -> Option<Money>;
    pub fn split(self, parts: usize) -> Vec<Money>;
}
```

Reply with the complete file in a single ```rust code block.
