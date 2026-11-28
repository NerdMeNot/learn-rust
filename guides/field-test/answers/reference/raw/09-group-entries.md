```rust
//! Summarising an activity log without copying it: every result borrows from the log.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub user: &'a str,
    pub action: &'a str,
}

/// One Entry per non-blank line; the entries borrow from `log`.
pub fn parse(log: &str) -> Vec<Entry<'_>> {
    log.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (user, action) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            Entry {
                user,
                action: action.trim(),
            }
        })
        .collect()
}

/// Each user with their actions: users in order of first appearance, actions in log order.
pub fn group_by_user<'a>(entries: &[Entry<'a>]) -> Vec<(&'a str, Vec<&'a str>)> {
    let mut groups: Vec<(&'a str, Vec<&'a str>)> = Vec::new();
    // Where each user's group is in `groups`. The Vec keeps the order; the map is only an index.
    let mut position: HashMap<&'a str, usize> = HashMap::new();
    for entry in entries {
        let i = *position.entry(entry.user).or_insert_with(|| {
            groups.push((entry.user, Vec::new()));
            groups.len() - 1
        });
        if let Some((_, actions)) = groups.get_mut(i) {
            actions.push(entry.action);
        }
    }
    groups
}

/// The user with the most entries; on a tie, the one who appears first.
pub fn most_active<'a>(entries: &[Entry<'a>]) -> Option<&'a str> {
    let mut best: Option<(&'a str, usize)> = None;
    for (user, actions) in group_by_user(entries) {
        // Strictly more: an equal count later in the log does not replace an earlier user.
        if best.is_none_or(|(_, count)| actions.len() > count) {
            best = Some((user, actions.len()));
        }
    }
    best.map(|(user, _)| user)
}
```
