```rust
//! A shell-style command history that keeps the most recent `capacity` entries.

use std::collections::VecDeque;

/// A bounded history of command strings. When full, the oldest entry is evicted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History {
    entries: VecDeque<String>,
    capacity: usize,
}

impl History {
    /// Creates an empty history that retains at most `capacity` entries.
    /// A capacity of `0` retains nothing.
    pub fn new(capacity: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            capacity,
        }
    }

    /// Appends `entry` as the newest item, evicting the oldest if at capacity.
    pub fn push(&mut self, entry: &str) {
        if self.capacity == 0 {
            return;
        }
        if self.entries.len() == self.capacity {
            self.entries.pop_front();
        }
        self.entries.push_back(entry.to_owned());
    }

    /// Returns the most recent entry, if any.
    pub fn latest(&self) -> Option<&str> {
        self.back(0)
    }

    /// `back(0)` is the latest. Returns `None` if `n` is out of range.
    pub fn back(&self, n: usize) -> Option<&str> {
        let len = self.entries.len();
        if n < len {
            self.entries.get(len - 1 - n).map(String::as_str)
        } else {
            None
        }
    }

    /// Iterates over entries from newest to oldest.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().rev().map(String::as_str)
    }

    /// Returns all entries starting with `prefix`, newest first.
    pub fn search(&self, prefix: &str) -> Vec<&str> {
        self.iter().filter(|e| e.starts_with(prefix)).collect()
    }

    /// Number of entries currently stored.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if no entries are stored.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_history() {
        let h = History::new(3);
        assert!(h.is_empty());
        assert_eq!(h.len(), 0);
        assert_eq!(h.latest(), None);
        assert_eq!(h.back(0), None);
        assert_eq!(h.iter().count(), 0);
    }

    #[test]
    fn push_and_navigate() {
        let mut h = History::new(3);
        h.push("a");
        h.push("b");
        assert_eq!(h.len(), 2);
        assert_eq!(h.latest(), Some("b"));
        assert_eq!(h.back(0), Some("b"));
        assert_eq!(h.back(1), Some("a"));
        assert_eq!(h.back(2), None);
    }

    #[test]
    fn evicts_oldest_at_capacity() {
        let mut h = History::new(2);
        h.push("a");
        h.push("b");
        h.push("c");
        assert_eq!(h.len(), 2);
        assert_eq!(h.iter().collect::<Vec<_>>(), vec!["c", "b"]);
        assert_eq!(h.back(1), Some("b"));
        assert_eq!(h.back(2), None);
    }

    #[test]
    fn zero_capacity_stores_nothing() {
        let mut h = History::new(0);
        h.push("a");
        assert!(h.is_empty());
        assert_eq!(h.latest(), None);
    }

    #[test]
    fn search_is_prefix_and_newest_first() {
        let mut h = History::new(10);
        h.push("git status");
        h.push("ls");
        h.push("git push");
        h.push("gitk");
        assert_eq!(h.search("git"), vec!["gitk", "git push", "git status"]);
        assert_eq!(h.search("git p"), vec!["git push"]);
        assert!(h.search("xyz").is_empty());
        assert_eq!(h.search("").len(), 4);
    }
}
```

Choices I made where the spec was silent:
- `iter()` yields newest first, to match `back()` and `search()`. Tell me if you want oldest first.
- `new(0)` is allowed and stores nothing.
- Every pushed string is kept, including empty strings and consecutive duplicates. Shells often skip those, so that's easy to add in `push` if you want it.
- The file includes a small `#[cfg(test)]` module. I haven't compiled or run it here.