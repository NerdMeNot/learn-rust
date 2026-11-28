```rust
use std::collections::{HashSet, VecDeque};

/// A shell-style command history that keeps the most recent `capacity` entries.
#[derive(Debug, Clone)]
pub struct History {
    entries: VecDeque<String>,
    capacity: usize,
}

impl History {
    pub fn new(capacity: usize) -> Self {
        History {
            entries: VecDeque::with_capacity(capacity.min(1024)),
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
        let len = self.entries.len();
        if n < len {
            self.entries.get(len - 1 - n).map(String::as_str)
        } else {
            None
        }
    }

    /// All entries, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(String::as_str)
    }

    /// Entries that start with `prefix`, most recent first. Each distinct entry appears
    /// once, at the position of its most recent use.
    pub fn search(&self, prefix: &str) -> Vec<&str> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for entry in self.entries.iter().rev() {
            let s = entry.as_str();
            if s.starts_with(prefix) && seen.insert(s) {
                out.push(s);
            }
        }
        out
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_most_recent_within_capacity() {
        let mut h = History::new(2);
        h.push("a");
        h.push("b");
        h.push("c");
        assert_eq!(h.iter().collect::<Vec<_>>(), vec!["b", "c"]);
        assert_eq!(h.len(), 2);
    }

    #[test]
    fn skips_consecutive_duplicate_of_latest() {
        let mut h = History::new(5);
        h.push("ls");
        h.push("ls");
        h.push("pwd");
        h.push("ls");
        assert_eq!(h.iter().collect::<Vec<_>>(), vec!["ls", "pwd", "ls"]);
    }

    #[test]
    fn back_and_latest() {
        let mut h = History::new(3);
        assert_eq!(h.latest(), None);
        assert_eq!(h.back(0), None);
        h.push("x");
        h.push("y");
        assert_eq!(h.latest(), Some("y"));
        assert_eq!(h.back(0), Some("y"));
        assert_eq!(h.back(1), Some("x"));
        assert_eq!(h.back(2), None);
        assert_eq!(h.back(usize::MAX), None);
    }

    #[test]
    fn search_dedupes_at_most_recent_position() {
        let mut h = History::new(10);
        for e in ["git add", "git status", "ls", "git add", "git log"] {
            h.push(e);
        }
        assert_eq!(
            h.search("git"),
            vec!["git log", "git add", "git status"]
        );
        assert!(h.search("zzz").is_empty());
    }

    #[test]
    fn zero_capacity_keeps_nothing() {
        let mut h = History::new(0);
        h.push("a");
        assert!(h.is_empty());
        assert_eq!(h.latest(), None);
        assert!(h.search("").is_empty());
    }
}
```