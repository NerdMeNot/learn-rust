Please write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates): a least-recently-used cache with a fixed capacity.

The public API should be exactly:

```rust
pub struct LruCache<K, V> { /* up to you */ }

impl<K: std::hash::Hash + Eq + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self;
    /// Returns the value and marks the key as the most recently used.
    pub fn get(&mut self, key: &K) -> Option<&V>;
    /// Returns the value without changing which key is most recently used.
    pub fn peek(&self, key: &K) -> Option<&V>;
    /// Inserts or replaces. Replacing returns the old value and marks the key as the most
    /// recently used. Inserting a new key into a full cache first evicts the least
    /// recently used entry.
    pub fn put(&mut self, key: K, value: V) -> Option<V>;
    pub fn remove(&mut self, key: &K) -> Option<V>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn capacity(&self) -> usize;
}
```

A cache with capacity 0 stores nothing: `put` keeps nothing and returns `None`.

Reply with the complete file in a single ```rust code block.
