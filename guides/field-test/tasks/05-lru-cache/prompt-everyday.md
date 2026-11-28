Can you write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates): an LRU cache with a fixed capacity.

API:

```rust
pub struct LruCache<K, V> { /* up to you */ }

impl<K: std::hash::Hash + Eq + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self;
    pub fn get(&mut self, key: &K) -> Option<&V>;
    /// Like `get`, but does not count as a use.
    pub fn peek(&self, key: &K) -> Option<&V>;
    pub fn put(&mut self, key: K, value: V) -> Option<V>;
    pub fn remove(&mut self, key: &K) -> Option<V>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn capacity(&self) -> usize;
}
```

Reply with the complete file in a single ```rust code block.
