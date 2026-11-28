```rust
//! A shell-style command history that retains the most recent `capacity` entries.

use std::collections::VecDeque;

/// A bounded command history.
///
/// Entries are stored oldest-to-newest. When the history is full, pushing a
/// new entry evicts the oldest one. A history with capacity `0` stores nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History {
    entries: VecDeque<String>,
    capacity: usize,
}

impl History {
    /// Creates an empty history that keeps at most `capacity` entries.
    pub fn new(capacity: usize) -> Self {
        Self {
            entries: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    /// Records `entry` as the newest item, evicting the oldest if full.
    pub fn push(&mut self, entry: &str) {
        if self.capacity == 0 {
            return;
        }
        if self.entries.len() == self.capacity {
            self.entries.pop_front();
        }
        self.entries.push_back(entry.to_owned());
    }

    /// Returns the most recently pushed entry, if any.
    pub fn latest(&self) -> Option<&str> {
        self.entries.back().map(String::as_str)
    }

    /// Returns the entry `n` steps back from the newest.
    ///
    /// `back(0)` is the latest.
    pub fn back(&self, n: usize) -> Option<&str> {
        let idx = self.entries.len().checked_sub(n.checked_add(1)?)?;
        self.entries.get(idx).map(String::as_str)
    }

    /// Iterates over entries from oldest to newest.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(String::as_str)
    }

    /// Returns all entries starting with `prefix`, newest first.
    pub fn search(&self, prefix: &str) -> Vec<&str> {
        self.entries
            .iter()
            .rev()
            .filter(|e| e.starts_with(prefix))
            .map(String::as_str)
            .collect()
    }

    /// Returns the number of stored entries.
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
    fn empty() {
        let h = History::new(3);
        assert!(h.is_empty());
        assert_eq!(h.len(), 0);
        assert_eq!(h.latest(), None);
        assert_eq!(h.back(0), None);
        assert_eq!(h.iter().count(), 0);
        assert!(h.search("").is_empty());
    }

    #[test]
    fn push_and_back() {
        let mut h = History::new(3);
        h.push("ls");
        h.push("cd /tmp");
        h.push("echo hi");
        assert_eq!(h.latest(), Some("echo hi"));
        assert_eq!(h.back(0), Some("echo hi"));
        assert_eq!(h.back(1), Some("cd /tmp"));
        assert_eq!(h.back(2), Some("ls"));
        assert_eq!(h.back(3), None);
        assert_eq!(h.back(usize::MAX), None);
    }

    #[test]
    fn evicts_oldest() {
        let mut h = History::new(2);
        h.push("a");
        h.push("b");
        h.push("c");
        assert_eq!(h.len(), 2);
        assert_eq!(h.iter().collect::<Vec<_>>(), vec!["b", "c"]);
    }

    #[test]
    fn zero_capacity() {
        let mut h = History::new(0);
        h.push("a");
        assert!(h.is_empty());
        assert_eq!(h.latest(), None);
    }

    #[test]
    fn search_newest_first() {
        let mut h = History::new(10);
        for e in ["git status", "ls", "git commit", "git push", "cargo build"] {
            h.push(e);
        }
        assert_eq!(h.search("git"), vec!["git push", "git commit", "git status"]);
        assert_eq!(h.search("nope"), Vec::<&str>::new());
        assert_eq!(h.search("").len(), 5);
    }
}
```

Choices I made where the spec was open:
- `iter()` goes **oldest to newest**, which is how a shell lists history. `search` goes newest first, as you specified.
- **Capacity `0`** stores nothing.
- **Duplicates and empty strings are kept as-is.** If you want to skip consecutive duplicates (like bash's `ignoredups`), add a check in `push` against `self.latest()`.