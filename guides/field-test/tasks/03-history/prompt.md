Please write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates): a command history like a shell's, which keeps the most recent `capacity` entries.

The public API should be exactly:

```rust
pub struct History { /* up to you */ }

impl History {
    pub fn new(capacity: usize) -> Self;
    /// Adds an entry. If it is the same as the latest entry, it is not added again.
    /// When the history is full, the oldest entry is dropped to make room.
    pub fn push(&mut self, entry: &str);
    /// The most recent entry.
    pub fn latest(&self) -> Option<&str>;
    /// The entry `n` steps back: `back(0)` is the latest, `back(1)` the one before it.
    pub fn back(&self, n: usize) -> Option<&str>;
    /// All entries, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &str>;
    /// Entries that start with `prefix`, most recent first. Each distinct entry appears
    /// once, at the position of its most recent use.
    pub fn search(&self, prefix: &str) -> Vec<&str>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
```

A history with capacity 0 keeps nothing.

Reply with the complete file in a single ```rust code block.
