Can you write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates) with functions that merge already-sorted sequences?

```rust
pub fn merge<T: Ord + Clone>(a: &[T], b: &[T]) -> Vec<T>;

/// `a` and `b` are sorted by `key`.
pub fn merge_by_key<T, K: Ord>(a: Vec<T>, b: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T>;

pub fn merge_all<T: Ord>(lists: Vec<Vec<T>>) -> Vec<T>;
```

Reply with the complete file in a single ```rust code block.
