```rust
//! A shell-like command history that keeps the most recent `capacity` entries.

use std::collections::{HashSet, VecDeque};

/// A bounded command history. Entries are stored oldest first.
#[derive(Debug, Clone)]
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

    /// Adds an entry. If it is the same as the latest entry, it is not added again.
    /// When the history is full, the oldest entry is dropped to make room.
    pub fn push(&mut self, entry: &str) {
        if self.capacity == 0 {
            return;
        }
        if self.latest() == Some(entry) {
            return;
        }
        if self.entries.len() >= self.capacity {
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
        let len = self.entries.len();
        if n >= len {
            return None;
        }
        self.entries.get(len - 1 - n).map(String::as_str)
    }

    /// All entries, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(String::as_str)
    }

    /// Entries that start with `prefix`, most recent first. Each distinct entry appears
    /// once, at the position of its most recent use.
    pub fn search(&self, prefix: &str) -> Vec<&str> {
        let mut seen = HashSet::new();
        self.entries
            .iter()
            .rev()
            .map(String::as_str)
            .filter(|e| e.starts_with(prefix))
            .filter(|e| seen.insert(*e))
            .collect()
    }

    /// Number of entries currently stored.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the history holds no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_and_latest() {
        let mut h = History::new(3);
        assert!(h.is_empty());
        assert_eq!(h.latest(), None);
        h.push("ls");
        h.push("cd /");
        assert_eq!(h.latest(), Some("cd /"));
        assert_eq!(h.len(), 2);
    }

    #[test]
    fn consecutive_duplicates_are_skipped() {
        let mut h = History::new(5);
        h.push("ls");
        h.push("ls");
        h.push("pwd");
        h.push("ls");
        assert_eq!(h.iter().collect::<Vec<_>>(), vec!["ls", "pwd", "ls"]);
    }

    #[test]
    fn oldest_is_dropped_when_full() {
        let mut h = History::new(2);
        h.push("a");
        h.push("b");
        h.push("c");
        assert_eq!(h.iter().collect::<Vec<_>>(), vec!["b", "c"]);
        assert_eq!(h.len(), 2);
    }

    #[test]
    fn back_indexes_from_latest() {
        let mut h = History::new(3);
        h.push("a");
        h.push("b");
        h.push("c");
        assert_eq!(h.back(0), Some("c"));
        assert_eq!(h.back(1), Some("b"));
        assert_eq!(h.back(2), Some("a"));
        assert_eq!(h.back(3), None);
        assert_eq!(h.back(usize::MAX), None);
    }

    #[test]
    fn search_dedups_by_most_recent_use() {
        let mut h = History::new(10);
        for e in ["git status", "ls", "git commit", "git status", "gcc x.c"] {
            h.push(e);
        }
        assert_eq!(h.search("git"), vec!["git status", "git commit"]);
        assert_eq!(h.search("g"), vec!["gcc x.c", "git status", "git commit"]);
        assert!(h.search("zzz").is_empty());
        assert_eq!(h.search("").len(), 4);
    }

    #[test]
    fn zero_capacity_keeps_nothing() {
        let mut h = History::new(0);
        h.push("ls");
        assert!(h.is_empty());
        assert_eq!(h.len(), 0);
        assert_eq!(h.latest(), None);
        assert_eq!(h.back(0), None);
        assert_eq!(h.iter().count(), 0);
        assert!(h.search("").is_empty());
    }
}
```