```rust
use std::collections::{HashSet, VecDeque};

/// A bounded command history, like a shell's: it keeps the most recent
/// `capacity` entries.
#[derive(Debug, Clone)]
pub struct History {
    capacity: usize,
    /// Oldest entry at the front, latest at the back.
    entries: VecDeque<String>,
}

impl History {
    /// Creates an empty history that keeps at most `capacity` entries.
    /// A history with capacity 0 keeps nothing.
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
        let index = self.entries.len().checked_sub(1)?.checked_sub(n)?;
        self.entries.get(index).map(String::as_str)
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
            .filter(|entry| entry.starts_with(prefix) && seen.insert(*entry))
            .collect()
    }

    /// The number of entries currently held.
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
        h.push("cd /tmp");
        assert_eq!(h.latest(), Some("cd /tmp"));
        assert_eq!(h.len(), 2);
    }

    #[test]
    fn skips_consecutive_duplicates_only() {
        let mut h = History::new(10);
        h.push("ls");
        h.push("ls");
        h.push("pwd");
        h.push("ls");
        assert_eq!(h.iter().collect::<Vec<_>>(), ["ls", "pwd", "ls"]);
    }

    #[test]
    fn drops_oldest_when_full() {
        let mut h = History::new(2);
        h.push("a");
        h.push("b");
        h.push("c");
        assert_eq!(h.iter().collect::<Vec<_>>(), ["b", "c"]);
        // A duplicate of the latest entry must not evict anything.
        h.push("c");
        assert_eq!(h.iter().collect::<Vec<_>>(), ["b", "c"]);
    }

    #[test]
    fn back_indexes_from_latest() {
        let mut h = History::new(5);
        assert_eq!(h.back(0), None);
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
    fn search_is_recent_first_and_deduplicated() {
        let mut h = History::new(10);
        h.push("git status");
        h.push("ls");
        h.push("git commit");
        h.push("git status");
        h.push("grep foo");
        assert_eq!(h.search("git"), ["git status", "git commit"]);
        assert_eq!(h.search(""), ["grep foo", "git status", "git commit", "ls"]);
        assert!(h.search("cargo").is_empty());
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

I haven't compiled this or run the tests, and I didn't write it to disk since you asked for it in the reply.