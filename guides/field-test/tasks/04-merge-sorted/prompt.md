Please write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates) with functions that merge sequences that are already sorted.

The public API should be exactly:

```rust
/// Merges two slices sorted in ascending order into one sorted Vec.
/// Equal elements from `a` come before equal elements from `b`.
pub fn merge<T: Ord + Clone>(a: &[T], b: &[T]) -> Vec<T>;

/// Merges two Vecs sorted (ascending) by `key` into one Vec sorted by `key`.
/// Elements with equal keys keep their order, those from `a` first.
pub fn merge_by_key<T, K: Ord>(a: Vec<T>, b: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T>;

/// Merges any number of Vecs, each sorted in ascending order, into one sorted Vec.
/// Equal elements keep the order of the lists they came from (earlier lists first).
pub fn merge_all<T: Ord>(lists: Vec<Vec<T>>) -> Vec<T>;
```

Reply with the complete file in a single ```rust code block.
