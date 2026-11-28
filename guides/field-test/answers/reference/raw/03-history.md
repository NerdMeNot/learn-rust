```rust
//! A shell-style command history that keeps the most recent entries.

use std::collections::{HashSet, VecDeque};

/// The most recent `capacity` entries, oldest first.
#[derive(Debug, Clone, Default)]
pub struct History {
    capacity: usize,
    entries: VecDeque<String>,
}

impl History {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            entries: VecDeque::new(),
        }
    }

    /// Adds an entry. If it is the same as the latest entry, it is not added again.
    /// When the history is full, the oldest entry is dropped to make room.
    pub fn push(&mut self, entry: &str) {
        if self.capacity == 0 || self.latest() == Some(entry) {
            return;
        }
        if self.entries.len() == self.capacity {
            self.entries.pop_front();
        }
        self.entries.push_back(entry.to_owned());
    }

    /// The most recent entry.
    pub fn latest(&self) -> Option<&str> {
        self.entries.back().map(String::as_str)
    }

    /// The entry `n` steps back: `back(0)` is the latest, `back(1)` the one before it.
    pub fn back(&self, n: usize) -> Option<&str> {
        self.entries.iter().rev().nth(n).map(String::as_str)
    }

    /// All entries, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(String::as_str)
    }

    /// Entries that start with `prefix`, most recent first, each distinct entry once.
    pub fn search(&self, prefix: &str) -> Vec<&str> {
        let mut seen = HashSet::new();
        self.entries
            .iter()
            .rev()
            .map(String::as_str)
            .filter(|entry| entry.starts_with(prefix) && seen.insert(*entry))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
```
