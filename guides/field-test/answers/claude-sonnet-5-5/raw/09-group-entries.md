```rust
//! Summarise an activity log where each line is `<user> <action...>`.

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
        .map(|line| match line.split_once(char::is_whitespace) {
            Some((user, rest)) => Entry {
                user,
                action: rest.trim(),
            },
            None => Entry {
                user: line,
                action: "",
            },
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
    let mut counts: Vec<(&'a str, usize)> = Vec::new();
    let mut index: HashMap<&'a str, usize> = HashMap::new();

    for entry in entries {
        let i = *index.entry(entry.user).or_insert_with(|| {
            counts.push((entry.user, 0));
            counts.len() - 1
        });
        counts[i].1 += 1;
    }

    let mut best: Option<(&'a str, usize)> = None;
    for (user, count) in counts {
        // Strict `>` keeps the earliest-appearing user on a tie.
        if best.is_none_or(|(_, best_count)| count > best_count) {
            best = Some((user, count));
        }
    }
    best.map(|(user, _)| user)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "  alice opened report.pdf  \n\
                       \n\
                       bob\tlogged in\r\n\
                       alice   closed   report.pdf\n\
                       carol\n\
                       \t  \n\
                       bob logged out\n";

    #[test]
    fn parses_lines() {
        let entries = parse(LOG);
        assert_eq!(
            entries,
            vec![
                Entry { user: "alice", action: "opened report.pdf" },
                Entry { user: "bob", action: "logged in" },
                Entry { user: "alice", action: "closed   report.pdf" },
                Entry { user: "carol", action: "" },
                Entry { user: "bob", action: "logged out" },
            ]
        );
    }

    #[test]
    fn parses_empty_log() {
        assert!(parse("").is_empty());
        assert!(parse("  \n\t\n").is_empty());
    }

    #[test]
    fn groups_users() {
        let entries = parse(LOG);
        assert_eq!(
            group_by_user(&entries),
            vec![
                ("alice", vec!["opened report.pdf", "closed   report.pdf"]),
                ("bob", vec!["logged in", "logged out"]),
                ("carol", vec![""]),
            ]
        );
    }

    #[test]
    fn most_active_breaks_ties_by_first_appearance() {
        let entries = parse(LOG);
        assert_eq!(most_active(&entries), Some("alice"));
        assert_eq!(most_active(&parse("x a\ny b\ny c")), Some("y"));
        assert_eq!(most_active(&[]), None);
    }
}
```