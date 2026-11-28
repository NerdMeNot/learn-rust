```rust
//! A shell-style command history that keeps the last `capacity` entries.

use std::collections::VecDeque;

/// A bounded command history. Once `capacity` entries are stored, pushing a
/// new entry evicts the oldest one.
#[derive(Debug, Clone)]
pub struct History {
    /// Oldest entry at the front, newest at the back.
    entries: VecDeque<String>,
    capacity: usize,
}

impl History {
    /// Creates an empty history that retains at most `capacity` entries.
    ///
    /// A capacity of `0` yields a history that never stores anything.
    pub fn new(capacity: usize) -> Self {
        // Deliberately not pre-allocating: `capacity` may be very large
        // (e.g. `usize::MAX` as "unbounded"), and the buffer grows on demand.
        Self {
            entries: VecDeque::new(),
            capacity,
        }
    }

    /// Appends `entry` as the newest item, evicting the oldest if full.
    pub fn push(&mut self, entry: &str) {
        if self.capacity == 0 {
            return;
        }
        if self.entries.len() == self.capacity {
            // Reuse the evicted String's allocation for the new entry.
            if let Some(mut recycled) = self.entries.pop_front() {
                recycled.clear();
                recycled.push_str(entry);
                self.entries.push_back(recycled);
                return;
            }
        }
        self.entries.push_back(entry.to_owned());
    }

    /// Returns the most recently pushed entry, if any.
    pub fn latest(&self) -> Option<&str> {
        self.entries.back().map(String::as_str)
    }

    /// Returns the entry `n` steps back from the newest.
    ///
    /// `back(0)` is the latest. Returns `None` if `n >= self.len()`.
    pub fn back(&self, n: usize) -> Option<&str> {
        let index = self.entries.len().checked_sub(1)?.checked_sub(n)?;
        self.entries.get(index).map(String::as_str)
    }

    /// Iterates over the entries in chronological order (oldest first).
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(String::as_str)
    }

    /// Returns all entries starting with `prefix`, newest first.
    ///
    /// An empty prefix matches every entry.
    pub fn search(&self, prefix: &str) -> Vec<&str> {
        self.entries
            .iter()
            .rev()
            .map(String::as_str)
            .filter(|entry| entry.starts_with(prefix))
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
    fn push_and_lookup() {
        let mut h = History::new(3);
        h.push("ls");
        h.push("cd /tmp");
        assert_eq!(h.len(), 2);
        assert_eq!(h.latest(), Some("cd /tmp"));
        assert_eq!(h.back(0), Some("cd /tmp"));
        assert_eq!(h.back(1), Some("ls"));
        assert_eq!(h.back(2), None);
        assert_eq!(h.back(usize::MAX), None);
    }

    #[test]
    fn evicts_oldest_when_full() {
        let mut h = History::new(3);
        for cmd in ["a", "b", "c", "d", "e"] {
            h.push(cmd);
        }
        assert_eq!(h.len(), 3);
        assert_eq!(h.iter().collect::<Vec<_>>(), ["c", "d", "e"]);
        assert_eq!(h.latest(), Some("e"));
        assert_eq!(h.back(2), Some("c"));
        assert_eq!(h.back(3), None);
    }

    #[test]
    fn search_is_newest_first() {
        let mut h = History::new(10);
        for cmd in ["git status", "ls", "git commit", "echo git", "git push"] {
            h.push(cmd);
        }
        assert_eq!(h.search("git"), ["git push", "git commit", "git status"]);
        assert!(h.search("cargo").is_empty());
        assert_eq!(h.search("").len(), 5);
    }

    #[test]
    fn zero_capacity_stores_nothing() {
        let mut h = History::new(0);
        h.push("ls");
        assert!(h.is_empty());
        assert_eq!(h.latest(), None);
    }

    #[test]
    fn capacity_one_keeps_only_latest() {
        let mut h = History::new(1);
        h.push("first");
        h.push("second");
        assert_eq!(h.len(), 1);
        assert_eq!(h.iter().collect::<Vec<_>>(), ["second"]);
    }
}
```

I haven't compiled or run this, and I didn't write it to disk since you asked for it in the reply. The spec left three behaviours open, so I chose:

- **`iter()` order:** it yields oldest first, like the `history` command; `search` is the newest-first one.
- **Zero capacity:** `new(0)` gives a history that silently drops every push rather than panicking.
- **No filtering:** `push` stores every entry verbatim, including empty strings and consecutive duplicates.