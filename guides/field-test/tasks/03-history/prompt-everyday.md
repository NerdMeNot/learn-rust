Can you write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates): a shell-style command history that keeps the last `capacity` entries.

API:

```rust
pub struct History { /* up to you */ }

impl History {
    pub fn new(capacity: usize) -> Self;
    pub fn push(&mut self, entry: &str);
    pub fn latest(&self) -> Option<&str>;
    /// `back(0)` is the latest.
    pub fn back(&self, n: usize) -> Option<&str>;
    pub fn iter(&self) -> impl Iterator<Item = &str>;
    /// Newest first.
    pub fn search(&self, prefix: &str) -> Vec<&str>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
```

Reply with the complete file in a single ```rust code block.
