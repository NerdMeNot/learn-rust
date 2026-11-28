```rust
//! A shell-style command history that keeps the most recent `capacity` entries.

use std::collections::VecDeque;

/// A bounded command history. When full, pushing a new entry evicts the oldest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct History {
    entries: VecDeque<String>,
    capacity: usize,
}

impl History {
    /// Creates an empty history that retains at most `capacity` entries.
    /// A capacity of 0 yields a history that never stores anything.
    pub fn new(capacity: usize) -> Self {
        Self {
            entries: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    /// Records `entry` as the newest item, evicting the oldest if at capacity.
    pub fn push(&mut self, entry: &str) {
        if self.capacity == 0 {
            return;
        }
        if self.entries.len() == self.capacity {
            self.entries.pop_front();
        }
        self.entries.push_back(entry.to_owned());
    }

    /// The most recently pushed entry, if any.
    pub fn latest(&self) -> Option<&str> {
        self.entries.back().map(String::as_str)
    }

    /// The entry `n` steps back from the newest. `back(0)` is the latest.
    pub fn back(&self, n: usize) -> Option<&str> {
        let len = self.entries.len();
        if n >= len {
            return None;
        }
        self.entries.get(len - 1 - n).map(String::as_str)
    }

    /// Iterates over entries from oldest to newest (like the `history` command).
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(String::as_str)
    }

    /// All entries starting with `prefix`, newest first.
    pub fn search(&self, prefix: &str) -> Vec<&str> {
        self.entries
            .iter()
            .rev()
            .map(String::as_str)
            .filter(|e| e.starts_with(prefix))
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
    fn empty_history() {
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
        h.push("pwd");
        assert_eq!(h.latest(), Some("pwd"));
        assert_eq!(h.back(0), Some("pwd"));
        assert_eq!(h.back(1), Some("cd /tmp"));
        assert_eq!(h.back(2), Some("ls"));
        assert_eq!(h.back(3), None);
        assert_eq!(h.back(usize::MAX), None);
    }

    #[test]
    fn evicts_oldest_when_full() {
        let mut h = History::new(2);
        h.push("a");
        h.push("b");
        h.push("c");
        assert_eq!(h.len(), 2);
        assert_eq!(h.iter().collect::<Vec<_>>(), vec!["b", "c"]);
    }

    #[test]
    fn zero_capacity_stores_nothing() {
        let mut h = History::new(0);
        h.push("ls");
        assert!(h.is_empty());
        assert_eq!(h.latest(), None);
    }

    #[test]
    fn iter_is_oldest_first() {
        let mut h = History::new(5);
        for e in ["one", "two", "three"] {
            h.push(e);
        }
        assert_eq!(h.iter().collect::<Vec<_>>(), vec!["one", "two", "three"]);
    }

    #[test]
    fn search_is_newest_first() {
        let mut h = History::new(10);
        for e in ["git status", "ls", "git commit", "cargo test", "git push"] {
            h.push(e);
        }
        assert_eq!(h.search("git"), vec!["git push", "git commit", "git status"]);
        assert_eq!(h.search("cargo"), vec!["cargo test"]);
        assert!(h.search("rm").is_empty());
        assert_eq!(h.search("").len(), 5);
    }
}
```

Design choices worth noting:
- `iter()` yields oldest → newest, matching the shell `history` command; `search` is newest-first as specified.
- `capacity == 0` makes `push` a no-op rather than panicking.
- Duplicates (including consecutive ones) are stored as-is; add a check in `push` if you want `HISTCONTROL=ignoredups`-style behavior.