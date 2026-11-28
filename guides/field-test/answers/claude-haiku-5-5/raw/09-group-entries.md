```rust
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub user: &'a str,
    pub action: &'a str,
}

/// One Entry per non-blank line. Whitespace at the start and end of a line is ignored.
/// The user is the first whitespace-separated word; the action is the rest of the line
/// with surrounding whitespace removed ("" if there is none). Entries borrow from `log`.
pub fn parse(log: &str) -> Vec<Entry<'_>> {
    log.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (user, action) = match line.split_once(char::is_whitespace) {
                Some((user, rest)) => (user, rest.trim()),
                None => (line, ""),
            };
            Entry { user, action }
        })
        .collect()
}

/// Each user with their actions: users in order of first appearance, actions in log order.
pub fn group_by_user<'a>(entries: &[Entry<'a>]) -> Vec<(&'a str, Vec<&'a str>)> {
    let mut groups: Vec<(&'a str, Vec<&'a str>)> = Vec::new();
    let mut index: HashMap<&'a str, usize> = HashMap::new();

    for entry in entries {
        let i = *index.entry(entry.user).or_insert_with(|| {
            groups.push((entry.user, Vec::new()));
            groups.len() - 1
        });
        groups[i].1.push(entry.action);
    }

    groups
}

/// The user with the most entries; on a tie, the one who appears first.
/// None if there are no entries.
pub fn most_active<'a>(entries: &[Entry<'a>]) -> Option<&'a str> {
    let mut best: Option<(&'a str, usize)> = None;

    for (user, actions) in group_by_user(entries) {
        match best {
            Some((_, count)) if count >= actions.len() => {}
            _ => best = Some((user, actions.len())),
        }
    }

    best.map(|(user, _)| user)
}
```

`group_by_user` builds the groups in one pass with a `HashMap` from user to group index, so lookups stay O(1). `most_active` reuses it and replaces the current best only on a strictly larger count, which keeps the earliest user on ties.